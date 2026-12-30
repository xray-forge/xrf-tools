use std::sync::Arc;

use xrf_math::Vector3d;
use xrf_skeleton::{Clip, ClipTrack};

use crate::animation::bone_key::BoneKey;

/// One motion ready to play on one skeleton, from [`crate::AnimatedSkeleton::find_clip`].
#[derive(Clone, Debug)]
pub struct AnimationClip {
  pub(crate) clip: Arc<Clip>,
  pub(crate) tracks: Arc<[ClipTrack]>,
  /// Track that drives each bone of the skeleton, or `None`.
  pub(crate) bones: Arc<[Option<usize>]>,
  /// Partitions the motion plays on: its own, or all of them when it names none (`BI_NONE`); a single `None` for a
  /// skeleton without partitions.
  pub(crate) partitions: Arc<[Option<u16>]>,
}

impl AnimationClip {
  /// Rounding, in seconds, that keeps a wrapped time short of the last frame, `EPS`.
  const END_EPSILON: f32 = 0.00001;

  pub fn get_name(&self) -> &str {
    &self.clip.name
  }

  /// Returns the declared number of frames.
  pub fn count_frames(&self) -> u32 {
    self.clip.frame_count
  }

  /// Returns the time of `frame` in the motion, in seconds.
  pub fn get_frame_time(&self, frame: u32) -> f32 {
    self.clip.get_frame_time(frame)
  }

  /// Returns the length in seconds at the motion's frame rate, `CMotion::GetLength`.
  pub fn get_length(&self) -> f32 {
    self.clip.get_length()
  }

  /// Returns the playback speed, `CMotionDef::Speed`.
  pub fn get_speed(&self) -> f32 {
    self.clip.speed
  }

  /// Returns the weight gained per second while blending in, `CMotionDef::Accrue`.
  pub fn get_accrue(&self) -> f32 {
    self.clip.blend_in_rate
  }

  /// Returns the weight per second that a replaced motion loses, `CMotionDef::Falloff`.
  pub fn get_falloff(&self) -> f32 {
    self.clip.blend_out_rate
  }

  /// Returns whether the motion holds its last key rather than looping, `esmStopAtEnd`.
  pub fn is_stopped_at_end(&self) -> bool {
    !self.clip.is_looped
  }

  /// Returns the time at which the motion wraps or stops. It is a frame before the end, `SAMPLE_SPF + EPS`, so a loop
  /// never plays the stretch from its last key back to its first.
  pub(crate) fn get_end(&self) -> f32 {
    self.get_length() - (self.get_frame_time(1) + Self::END_EPSILON)
  }

  pub(crate) fn get_partitions(&self) -> &[Option<u16>] {
    &self.partitions
  }

  /// Returns whether the motion plays on bones of `partition`; either side without a partition matches all.
  pub fn covers(&self, partition: Option<u16>) -> bool {
    self.partitions.iter().any(|own| match (own, partition) {
      (Some(own), Some(other)) => *own == other,
      _ => true,
    })
  }

  /// Returns whether both are the same motion on the same skeleton.
  pub(crate) fn is_same(&self, other: &Self) -> bool {
    Arc::ptr_eq(&self.tracks, &other.tracks) && Arc::ptr_eq(&self.bones, &other.bones)
  }

  /// Wraps `time` into the loop, or clamps it to the end of a motion that stops there, as `CBlend::update_time` does.
  pub fn wrap(&self, time: f32) -> f32 {
    let end: f32 = self.get_end();

    if self.is_stopped_at_end() {
      return time.clamp(0.0, end.max(0.0));
    }

    if end <= 0.0 {
      return 0.0;
    }

    time.rem_euclid(end)
  }

  /// Returns the local key of `bone` at `time`, interpolated between the two nearest frames (`Dequantize`); `None` for
  /// a bone the motion does not drive.
  ///
  /// Each key stream wraps past its last key.
  pub(crate) fn sample(&self, bone: usize, time: f32) -> Option<BoneKey> {
    let track: &ClipTrack = self.tracks.get((*self.bones.get(bone)?)?)?;
    let position: f32 = time.max(0.0) * self.clip.frame_rate;
    let frame: usize = position.floor() as usize;
    let share: f32 = (position - frame as f32).clamp(0.0, 1.0);
    let (rotation, next_rotation) = Self::get_pair(&track.rotations, frame)?;
    let (translation, next_translation) = Self::get_pair(&track.translations, frame)?;
    let (scale, next_scale) = Self::get_pair(&track.scales, frame).unwrap_or((&Vector3d::ONE, &Vector3d::ONE));

    Some(
      BoneKey {
        rotation: *rotation,
        translation: *translation,
        scale: *scale,
      }
      .interpolate(
        &BoneKey {
          rotation: *next_rotation,
          translation: *next_translation,
          scale: *next_scale,
        },
        share,
      ),
    )
  }

  /// Returns the keys at `frame` and the next frame, wrapping past the last; a stream of one key returns it twice.
  fn get_pair<T>(keys: &[T], frame: usize) -> Option<(&T, &T)> {
    match keys.len() {
      0 => None,
      1 => Some((&keys[0], &keys[0])),
      count => Some((&keys[frame % count], &keys[(frame + 1) % count])),
    }
  }
}

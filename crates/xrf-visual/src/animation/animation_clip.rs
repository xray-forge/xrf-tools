use std::sync::Arc;

use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonMotionPayload};

use crate::animation::bone_key::BoneKey;

/// One motion ready to play on one skeleton, from [`crate::AnimatedSkeleton::find_clip`].
#[derive(Clone, Debug)]
pub struct AnimationClip {
  name: Arc<str>,
  runs: Arc<[SkeletonBoneMotion]>,
  /// Key run that drives each bone of the skeleton, or `None`.
  bones: Arc<[Option<usize>]>,
  /// Partitions the motion plays on: its own, or all of them when it names none (`BI_NONE`); a single `None` for a
  /// skeleton without partitions.
  partitions: Arc<[Option<u16>]>,
  frames: u32,
  speed: f32,
  accrue: f32,
  falloff: f32,
  is_stopped_at_end: bool,
}

impl AnimationClip {
  /// Seconds between two keys, `SAMPLE_SPF`.
  const SECONDS_PER_FRAME: f32 = 1.0 / SkeletonMotionPayload::SAMPLE_FPS;

  /// Distance from the end at which a motion wraps or stops, `SAMPLE_SPF + EPS`, so a loop never plays the stretch from
  /// its last key back to its first.
  pub(crate) const END_EPSILON: f32 = Self::SECONDS_PER_FRAME + 0.00001;

  pub(crate) fn new(
    (name, definition): (&Arc<str>, &SkeletonMotionDefinition),
    (runs, bones): (Arc<[SkeletonBoneMotion]>, Arc<[Option<usize>]>),
    (partitions, frames): (Arc<[Option<u16>]>, u32),
  ) -> Self {
    Self {
      name: Arc::clone(name),
      runs,
      bones,
      partitions,
      frames,
      speed: definition.get_playback_speed(),
      accrue: definition.get_engine_accrue(),
      falloff: definition.get_engine_falloff(),
      is_stopped_at_end: SkeletonMotionFlag::StopAtEnd.is_set_in(definition.flags),
    }
  }

  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns the declared number of frames.
  pub fn count_frames(&self) -> u32 {
    self.frames
  }

  /// Returns the time of `frame` in a motion, in seconds.
  pub fn get_frame_time(frame: u32) -> f32 {
    frame as f32 * Self::SECONDS_PER_FRAME
  }

  /// Returns the length in seconds at the sample rate, `CMotion::GetLength`.
  pub fn get_length(&self) -> f32 {
    self.frames as f32 * Self::SECONDS_PER_FRAME
  }

  /// Returns the playback speed, `CMotionDef::Speed`, or 1 when the stored speed quantises to zero.
  pub fn get_speed(&self) -> f32 {
    self.speed
  }

  /// Returns the weight gained per second while blending in, `CMotionDef::Accrue`.
  pub fn get_accrue(&self) -> f32 {
    self.accrue
  }

  /// Returns the weight per second that a replaced motion loses, `CMotionDef::Falloff`.
  pub fn get_falloff(&self) -> f32 {
    self.falloff
  }

  /// Returns whether the motion holds its last key rather than looping, `esmStopAtEnd`.
  pub fn is_stopped_at_end(&self) -> bool {
    self.is_stopped_at_end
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
    Arc::ptr_eq(&self.runs, &other.runs) && Arc::ptr_eq(&self.bones, &other.bones)
  }

  /// Wraps `time` into the loop, or clamps it to the end of a motion that stops there, as `CBlend::update_time` does.
  pub fn wrap(&self, time: f32) -> f32 {
    let end: f32 = self.get_length() - Self::END_EPSILON;

    if self.is_stopped_at_end {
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
    let run: &SkeletonBoneMotion = self.runs.get((*self.bones.get(bone)?)?)?;
    let position: f32 = time.max(0.0) * SkeletonMotionPayload::SAMPLE_FPS;
    let frame: usize = position.floor() as usize;
    let share: f32 = (position - frame as f32).clamp(0.0, 1.0);
    let (rotation, next_rotation) = Self::get_pair(&run.rotations, frame)?;
    let (translation, next_translation) = Self::get_pair(&run.translations, frame)?;

    Some(
      BoneKey {
        rotation: *rotation,
        translation: *translation,
      }
      .interpolate(
        &BoneKey {
          rotation: *next_rotation,
          translation: *next_translation,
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

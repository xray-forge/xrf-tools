use std::sync::Arc;

use xrf_math::{Quaternion, Vector3d};
use xrf_skeleton::{Clip, ClipTrack};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;

/// Returns a quarter turn about the vertical axis.
pub(crate) fn quarter_turn() -> Quaternion {
  let half: f32 = std::f32::consts::FRAC_PI_4;

  Quaternion {
    x: 0.0,
    y: half.sin(),
    z: 0.0,
    w: half.cos(),
  }
}

pub(crate) fn key(rotation: Quaternion, x: f32) -> BoneKey {
  BoneKey {
    rotation,
    translation: Vector3d::new(x, 0.0, 0.0),
    scale: Vector3d::ONE,
  }
}

/// Creates how a looped clip of `frames` frames plays, 30 a second.
pub(crate) fn definition(name: &str, frames: u32) -> Clip {
  Clip {
    name: String::from(name),
    frame_rate: 30.0,
    frame_count: frames,
    speed: 1.0,
    blend_in_rate: 3.0,
    blend_out_rate: 2.5,
    is_looped: true,
    mask: None,
    marks: Vec::new(),
  }
}

/// Creates a clip of one bone that alternates between two keys, a quarter turn and 3 m along x apart.
pub(crate) fn clip(name: &str, frames: u32, partition: Option<u16>) -> AnimationClip {
  create(definition(name, frames), track(frames), partition)
}

/// Creates a [`clip`] that holds at its end.
pub(crate) fn stopping_clip(name: &str, frames: u32) -> AnimationClip {
  clip_of(
    Clip {
      is_looped: false,
      ..definition(name, frames)
    },
    track(frames),
  )
}

/// Creates a clip that moves one bone by `track`.
pub(crate) fn clip_of(clip: Clip, track: ClipTrack) -> AnimationClip {
  create(clip, track, Some(0))
}

/// Creates the keys of a [`clip`].
pub(crate) fn track(frames: u32) -> ClipTrack {
  let rotations: Vec<Quaternion> = (0..frames)
    .map(|frame| {
      if frame % 2 == 1 {
        quarter_turn()
      } else {
        Quaternion::IDENTITY
      }
    })
    .collect();
  let translations: Vec<Vector3d> = (0..frames)
    .map(|frame| Vector3d::new(if frame % 2 == 1 { 3.0 } else { 0.0 }, 0.0, 0.0))
    .collect();

  ClipTrack {
    rotations,
    translations,
    scales: Vec::new(),
  }
}

fn create(clip: Clip, track: ClipTrack, partition: Option<u16>) -> AnimationClip {
  AnimationClip {
    clip: Arc::new(clip),
    tracks: Arc::from([track]),
    bones: Arc::from([Some(0)]),
    partitions: Arc::from([partition]),
  }
}

pub(crate) fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-4, "expected {expected}, got {actual}");
}

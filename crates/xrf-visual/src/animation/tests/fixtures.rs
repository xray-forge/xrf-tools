use std::sync::Arc;

use xrf_math::{Quaternion, Vector3d};
use xrf_skeleton::{SkeletonBoneMotion, SkeletonMotionDefinition, SkeletonMotionFlag};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::bone_key::BoneKey;

/// A quarter turn about the vertical axis.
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
  }
}

pub(crate) fn definition(name: &str, flags: u32) -> SkeletonMotionDefinition {
  SkeletonMotionDefinition {
    name: String::from(name),
    flags,
    bone_or_part: 0,
    motion: 0,
    speed: 1.0,
    power: 1.0,
    accrue: 2.0,
    falloff: 2.0,
    marks: Vec::new(),
  }
}

/// A clip of one bone over `frames` frames, turning a quarter and moving 3 m along x from its first key to its second,
/// back at its third and on, played on `partition`.
pub(crate) fn clip(name: &str, frames: u32, partition: Option<u16>) -> AnimationClip {
  clip_flagged(name, (frames, 0), partition)
}

/// [`clip`] holding at its end.
pub(crate) fn stopping_clip(name: &str, frames: u32) -> AnimationClip {
  clip_flagged(name, (frames, SkeletonMotionFlag::StopAtEnd.mask()), Some(0))
}

fn clip_flagged(name: &str, (frames, flags): (u32, u32), partition: Option<u16>) -> AnimationClip {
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
  let runs: Arc<[SkeletonBoneMotion]> = Arc::from([SkeletonBoneMotion {
    rotations,
    translations,
  }]);

  AnimationClip::new(
    (&Arc::from(name), &definition(name, flags)),
    (runs, Arc::from([Some(0)])),
    (Arc::from([partition]), frames),
  )
}

pub(crate) fn assert_near(actual: f32, expected: f32) {
  assert!((actual - expected).abs() < 1e-4, "expected {expected}, got {actual}");
}

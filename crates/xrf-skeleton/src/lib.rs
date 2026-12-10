#![doc = include_str!("../README.md")]

mod bank;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
mod motions;
mod parameters;
mod physics;

pub use crate::bank::{SkeletonMotion, SkeletonMotionBank};
pub use crate::motions::{SkeletonBoneMotion, SkeletonMotionPayload};
pub use crate::parameters::{
  SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonMotionMark, SkeletonPart, SkeletonPartBone,
};
pub use crate::physics::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointKind, SkeletonJointLimit};

#![doc = include_str!("../README.md")]

pub(crate) mod clip;
pub(crate) mod skeleton;
#[cfg(test)]
mod tests;

pub use crate::clip::{Clip, ClipMark, ClipMask, ClipSet, ClipTrack, ClipTrackSource};
pub use crate::skeleton::{Bone, BoneJoint, HitShape, JointLimit, Skeleton};

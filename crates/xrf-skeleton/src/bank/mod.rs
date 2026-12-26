//! Motion bank of an `.omf` or a skinned OGF, pairing each definition with the payload at its ordinal.

mod skeleton_motion;
mod skeleton_motion_bank;
mod skeleton_motion_bank_edit;

pub use skeleton_motion::SkeletonMotion;
pub use skeleton_motion_bank::SkeletonMotionBank;

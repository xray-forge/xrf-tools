//! A motion bank, what `motions_value::load` reads from an `.omf` or a skinned OGF: the two motion chunks, with each
//! definition paired to the payload at its own ordinal.

mod skeleton_motion;
mod skeleton_motion_bank;
mod skeleton_motion_bank_edit;

pub use skeleton_motion::SkeletonMotion;
pub use skeleton_motion_bank::SkeletonMotionBank;

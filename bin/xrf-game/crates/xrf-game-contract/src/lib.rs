#![doc = include_str!("../README.md")]

pub(crate) mod combat;

pub use crate::combat::hit::Hit;
pub use crate::combat::hit_kind::HitKind;
pub use crate::combat::shot::Shot;
pub use crate::combat::shot_aim::ShotAim;
pub use crate::combat::view_state::ViewState;

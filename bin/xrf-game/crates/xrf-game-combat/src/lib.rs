#![doc = include_str!("../README.md")]

pub(crate) mod hit;
pub(crate) mod shot;
pub(crate) mod view;

pub use crate::hit::hit::Hit;
pub use crate::hit::hit_kind::HitKind;
pub use crate::shot::shot::Shot;
pub use crate::shot::shot_aim::ShotAim;
pub use crate::view::view_state::ViewState;

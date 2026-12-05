#![doc = include_str!("../README.md")]

pub(crate) mod gait;
pub(crate) mod hit;
pub(crate) mod motion;

#[cfg(test)]
mod tests;

pub use crate::gait::creature_gait::CreatureGait;
pub use crate::gait::creature_gaits::CreatureGaits;
pub use crate::gait::creature_kind::CreatureKind;
pub use crate::hit::creature_hit_boxes::CreatureHitBoxes;
pub use crate::hit::hit_box::HitBox;
pub use crate::motion::creature_cycle::CreatureCycle;
pub use crate::motion::creature_death_motions::CreatureDeathMotions;
pub use crate::motion::creature_motion::CreatureMotion;
pub use crate::motion::creature_motions::CreatureMotions;
pub use crate::motion::creature_motions_context::CreatureMotionsContext;

#![doc = include_str!("../README.md")]

pub(crate) mod gait;
pub(crate) mod motion;
pub(crate) mod state;

#[cfg(test)]
mod tests;

pub use crate::gait::creature_gait::CreatureGait;
pub use crate::gait::creature_gaits::CreatureGaits;
pub use crate::gait::creature_kind::CreatureKind;
pub use crate::motion::animation_config::AnimationConfig;
pub use crate::motion::creature_cycle::CreatureCycle;
pub use crate::motion::creature_death_motions::CreatureDeathMotions;
pub use crate::motion::creature_motion::CreatureMotion;
pub use crate::motion::creature_motions::CreatureMotions;
pub use crate::motion::creature_motions_context::CreatureMotionsContext;
pub use crate::motion::creature_stride::CreatureStride;
pub use crate::motion::motion_lead::MotionLead;
pub use crate::state::animation_stores::AnimationStores;

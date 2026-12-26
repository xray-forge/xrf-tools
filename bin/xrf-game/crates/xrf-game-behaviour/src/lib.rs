#![doc = include_str!("../README.md")]

pub(crate) mod attack;
pub(crate) mod monster;
pub(crate) mod perception;
pub(crate) mod reaction;

#[cfg(test)]
mod tests;

pub use crate::attack::attack_context::AttackContext;
pub use crate::attack::attack_controller::AttackController;
pub use crate::attack::attack_order::AttackOrder;
pub use crate::monster::attack_bodies::AttackBodies;
pub use crate::monster::attack_gait::AttackGait;
pub use crate::monster::attack_jump::AttackJump;
pub use crate::monster::monster_attack_configs::MonsterAttackConfigs;
pub use crate::perception::creature_memory::CreatureMemory;
pub use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;
pub use crate::perception::creature_perception_kind::CreaturePerceptionKind;
pub use crate::perception::hearing::creature_hearing::CreatureHearing;
pub use crate::perception::hearing::sound_factors::SoundFactors;
pub use crate::perception::memory_capacity::MemoryCapacity;
pub use crate::perception::perception::Perception;
pub use crate::perception::perception_context::PerceptionContext;
pub use crate::perception::perception_definitions::PerceptionDefinitions;
pub use crate::perception::sense::Sense;
pub use crate::perception::stimulus::Stimulus;
pub use crate::reaction::hit_reaction::HitReaction;
pub use crate::reaction::stagger::Stagger;
pub use crate::reaction::stagger_configs::StaggerConfigs;
pub use crate::reaction::stagger_context::StaggerContext;
pub use crate::reaction::staggers::Staggers;

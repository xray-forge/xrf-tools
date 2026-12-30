#![doc = include_str!("../README.md")]

pub(crate) mod config;
pub(crate) mod damage;
pub(crate) mod definition;
pub(crate) mod equipment;
pub(crate) mod hit;
pub(crate) mod hooks;
pub(crate) mod state;
pub(crate) mod system;
pub(crate) mod wound;

#[cfg(test)]
mod tests;

pub use crate::config::bone_protections::BoneProtections;
pub use crate::config::creature_visual_config::CreatureVisualConfig;
pub use crate::config::creature_visual_configs::CreatureVisualConfigs;
pub use crate::config::health_configs::HealthConfigs;
pub use crate::config::rank_immunity::RankImmunity;
pub use crate::damage::damage_rule::DamageRule;
pub use crate::damage::damage_rules::DamageRules;
pub use crate::definition::armor_bullets::ArmorBullets;
pub use crate::definition::armor_definition::ArmorDefinition;
pub use crate::definition::armor_definitions::ArmorDefinitions;
pub use crate::definition::armor_kind::ArmorKind;
pub use crate::definition::armor_piercing_bands::ArmorPiercingBands;
pub use crate::definition::armor_plate::ArmorPlate;
pub use crate::definition::armor_rule::ArmorRule;
pub use crate::definition::bone_hit_scale::BoneHitScale;
pub use crate::definition::bone_hit_scales::BoneHitScales;
pub use crate::definition::bone_zone::BoneZone;
pub use crate::definition::creature_condition::CreatureCondition;
pub use crate::definition::creature_health_definition::CreatureHealthDefinition;
pub use crate::definition::creature_health_definitions::CreatureHealthDefinitions;
pub use crate::definition::creature_health_kind::CreatureHealthKind;
pub use crate::definition::creature_hunger::CreatureHunger;
pub use crate::definition::creature_limp::CreatureLimp;
pub use crate::definition::damage_type_values::DamageTypeValues;
pub use crate::definition::defined_creature::DefinedCreature;
pub use crate::definition::defined_creatures::DefinedCreatures;
pub use crate::definition::hit_immunities::HitImmunities;
pub use crate::definition::hit_immunities_kind::HitImmunitiesKind;
pub use crate::definition::skin_armor::SkinArmor;
pub use crate::equipment::creature_equipment::CreatureEquipment;
pub use crate::equipment::worn_armor::WornArmor;
pub use crate::hit::creature_damage::CreatureDamage;
pub use crate::hit::creature_damage_model::CreatureDamageModel;
pub use crate::hit::creature_death::CreatureDeath;
pub use crate::hit::creature_immunities::CreatureImmunities;
pub use crate::hit::health_overrides::HealthOverrides;
pub use crate::hit::hit_immunities_source::HitImmunitiesSource;
pub use crate::hit::last_hit::LastHit;
pub use crate::hooks::health_hooks::{HealthHitModifier, HealthHooks};
pub use crate::state::health_stores::HealthStores;
pub use crate::system::health::Health;
pub use crate::system::health_context::HealthContext;
pub use crate::wound::creature_wound::CreatureWound;
pub use crate::wound::creature_wounds::CreatureWounds;

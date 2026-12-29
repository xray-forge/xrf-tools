#![doc = include_str!("../README.md")]

pub(crate) mod hooks;
pub(crate) mod loot;
pub(crate) mod release;

#[cfg(test)]
mod tests;

pub use crate::hooks::death_hooks::{DeathHooks, DeathLootModifier, DeathReleaseGuard};
pub use crate::loot::death_drop::DeathDrop;
pub use crate::loot::death_loot::DeathLoot;
pub use crate::loot::death_loot_config::DeathLootConfig;
pub use crate::loot::death_loot_plan::DeathLootPlan;
pub use crate::loot::death_loot_scene::DeathLootScene;
pub use crate::loot::drop_count::DropCount;
pub use crate::loot::loot_count_definition::LootCountDefinition;
pub use crate::loot::loot_counts_definition::LootCountsDefinition;
pub use crate::loot::loot_counts_definitions::LootCountsDefinitions;
pub use crate::loot::loot_counts_kind::LootCountsKind;
pub use crate::loot::loot_make::LootMake;
pub use crate::loot::loot_wear::LootWear;
pub use crate::release::body_release::BodyRelease;
pub use crate::release::body_release_config::BodyReleaseConfig;
pub use crate::release::body_release_scene::BodyReleaseScene;
pub use crate::release::corpse::Corpse;
pub use crate::release::corpses::Corpses;

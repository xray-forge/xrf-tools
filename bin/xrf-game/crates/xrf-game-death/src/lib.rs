#![doc = include_str!("../README.md")]

pub(crate) mod hooks;
pub(crate) mod loot;

#[cfg(test)]
mod tests;

pub use crate::hooks::death_hooks::{DeathHooks, DeathLootModifier};
pub use crate::loot::death_drop::DeathDrop;
pub use crate::loot::death_loot::DeathLoot;
pub use crate::loot::death_loot_config::DeathLootConfig;
pub use crate::loot::death_loot_plan::DeathLootPlan;
pub use crate::loot::death_loot_scene::DeathLootScene;
pub use crate::loot::drop_count::DropCount;
pub use crate::loot::loot_make::LootMake;
pub use crate::loot::loot_wear::LootWear;

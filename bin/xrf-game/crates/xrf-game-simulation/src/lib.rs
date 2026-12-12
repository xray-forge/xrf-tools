#![doc = include_str!("../README.md")]

pub(crate) mod character;
pub(crate) mod condlist;
pub(crate) mod config;
pub(crate) mod props;
pub(crate) mod smart;
pub(crate) mod squad;
pub(crate) mod start;

#[cfg(test)]
mod tests;

pub use crate::character::character_hooks::{CharacterChooser, CharacterHooks};
pub use crate::character::character_pick::CharacterPick;
pub use crate::character::simulation_characters::SimulationCharacters;
pub use crate::character::simulation_creature::SimulationCreature;
pub use crate::condlist::simulation_functions::{SimulationCondition, SimulationFunctions};
pub use crate::condlist::simulation_info_portions::SimulationInfoPortions;
pub use crate::config::simulation_config::SimulationConfig;
pub use crate::props::simulation_props::SimulationProps;
pub use crate::smart::smart_config::SmartConfig;
pub use crate::smart::smart_respawn::SmartRespawn;
pub use crate::smart::smart_spawn::SmartSpawn;
pub use crate::squad::squad_behaviour::SquadBehaviour;
pub use crate::squad::squad_description::SquadDescription;
pub use crate::squad::squad_size::SquadSize;
pub use crate::start::ring_formation::RingFormation;
pub use crate::start::simulation_place::SimulationPlace;
pub use crate::start::simulation_start::SimulationStart;
pub use crate::start::simulation_start_report::SimulationStartReport;
pub use crate::start::start_squad::StartSquad;

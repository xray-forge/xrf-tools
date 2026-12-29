use xrf_game_config::ConfigSource;
use xrf_game_facts::FactDefinitions;

use crate::smart::smart_spawn::SmartSpawn;

/// Inputs of the simulation configs.
#[derive(Clone, Copy)]
pub struct SimulationConfigParts<'a> {
  pub configs: &'a dyn ConfigSource,
  /// Facts that the conditions of the configs read.
  pub facts: &'a FactDefinitions,
  /// Names of the levels, in graph order.
  pub levels: &'a [String],
  /// Smart terrains placed in the levels.
  pub smarts: &'a [SmartSpawn],
}

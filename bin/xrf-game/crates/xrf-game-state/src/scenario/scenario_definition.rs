use xrf_collections::OrderedMap;
use xrf_game_definition::{Definition, DefinitionNamedValues, DefinitionReference};

use crate::scenario::scenario_expectation_definition::ScenarioExpectationDefinition;
use crate::scenario::scenario_kind::ScenarioKind;
use crate::scenario::scenario_step_definition::ScenarioStepDefinition;
use crate::spawn::new_game::new_game_kind::NewGameKind;

/// A test of the game, played without a window by `xrf-game run-scenarios`: a new game, what is done in it at which
/// tick, and what must then be true. The game is played twice, and must go the same way the second time while it is
/// saved and loaded. Its file stands outside the game's tree, which holds no scenario.
#[derive(Debug, Definition)]
#[definition(kind = ScenarioKind)]
pub struct ScenarioDefinition {
  /// New game it starts, in place of the one named `default`.
  pub new_game: Option<DefinitionReference<NewGameKind>>,
  /// Seed of every random draw.
  #[field(default = 1)]
  pub seed: u32,
  /// Length of the game. A second has 100 ticks.
  #[field(min = 1, unit = "ticks")]
  pub ticks: u32,
  /// Placements by the names that the script and the expectations give their objects: `objects.guide = north.guide`.
  /// They may stand in the files of the level too. One that the game does not place fails the scenario.
  pub objects: DefinitionNamedValues<String>,
  /// What is done, each step under a name of its own. Steps of one tick run in the order written.
  pub script: OrderedMap<String, ScenarioStepDefinition>,
  /// What must be true, each under a name of its own, at least one.
  pub expect: OrderedMap<String, ScenarioExpectationDefinition>,
}

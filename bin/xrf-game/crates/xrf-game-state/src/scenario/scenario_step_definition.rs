use xrf_game_definition::Definition;
use xrf_game_script::GameActionCall;

/// Actions that a scenario runs at one tick.
#[derive(Debug, Definition)]
pub struct ScenarioStepDefinition {
  /// Tick that takes the actions, counted from the start of the game.
  #[field(default = 0, unit = "ticks")]
  pub tick: u32,
  /// Actions it runs, in order, at least one. They may name the scenario's objects. A refused one fails the scenario.
  pub r#do: Vec<GameActionCall>,
}

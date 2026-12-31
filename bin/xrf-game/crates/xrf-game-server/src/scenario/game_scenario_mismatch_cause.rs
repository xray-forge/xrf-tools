use serde::Serialize;

/// What made the second play of a scenario differ from the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameScenarioMismatchCause {
  /// The game stepped otherwise from the same start.
  Step,
  /// Saving and loading the game changed it.
  SaveLoad,
}

use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Event of the game that a rule may wait for, which has a subject.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleEvent {
  /// A creature died. It is the subject.
  Death,
}

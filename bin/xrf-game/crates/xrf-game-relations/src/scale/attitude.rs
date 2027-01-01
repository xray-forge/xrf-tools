use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Attitude of one creature to another, from the worst up, as Unreal's `ETeamAttitude`.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Attitude {
  /// Takes the other for an enemy.
  Hostile,
  /// Leaves the other alone.
  Neutral,
  /// Takes the other for a friend.
  Friendly,
}

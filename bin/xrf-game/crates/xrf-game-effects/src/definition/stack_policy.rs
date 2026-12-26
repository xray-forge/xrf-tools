use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Action when an effect is put on a creature that already has it, like Unreal's stacking policies. An effect with
/// another definition in the group is always replaced.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StackPolicy {
  /// Replaces the effect with the new one, as X-Ray does for a booster of a kind already running.
  Replace,
  /// Restarts the duration of the effect.
  RefreshDuration,
  /// Adds the new duration to the time the effect has left.
  ExtendDuration,
  /// Adds one to the count of the effect, up to its limit, and restarts its duration. Its modifiers apply once for each
  /// count.
  Stack,
}

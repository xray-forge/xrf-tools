use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// What applying an effect does where its stack group already holds one on the creature, after Unreal's stacking
/// policies and Skyrim's keyword-sharing effects. An effect of another definition in the group is always replaced.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StackPolicy {
  /// The one held is taken off and the new one put on, X-Ray's rule for a booster of a kind already running.
  Replace,
  /// The same effect starts its duration over.
  RefreshDuration,
  /// The same effect lasts its new duration longer.
  ExtendDuration,
  /// The same effect counts one more, up to its limit, its modifiers taken that many times, and starts its duration
  /// over.
  Stack,
}

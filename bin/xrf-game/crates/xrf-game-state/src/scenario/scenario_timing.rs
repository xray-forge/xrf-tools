use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// When the condition of an expectation must hold.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioTiming {
  /// As its last tick is reached.
  At,
  /// At one tick at least of those from its first to its last.
  By,
  /// At every tick from its first to its last.
  Always,
  /// At none of the ticks from its first to its last.
  Never,
}

impl ScenarioTiming {
  /// Returns whether the expectation is met, once `tick` settles it: its condition `holds` there or not, and `last` is
  /// the last tick it is asked at.
  pub(crate) fn settle(self, tick: u32, last: u32, holds: bool) -> Option<bool> {
    let is_last: bool = tick == last;

    match self {
      Self::At => is_last.then_some(holds),
      Self::By => (holds || is_last).then_some(holds),
      Self::Always => (!holds || is_last).then_some(holds),
      Self::Never => (holds || is_last).then_some(!holds),
    }
  }
}

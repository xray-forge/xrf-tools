use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// State in which a quest ends. Every quest has each, and nothing leaves it.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestEnding {
  /// The quest is done.
  Done,
  /// The player failed it.
  Failed,
  /// It ended without success or failure, as when it was refused.
  Cancelled,
}

impl QuestEnding {
  pub const LIST: [Self; 3] = [Self::Done, Self::Failed, Self::Cancelled];

  /// Returns the name of the state.
  pub fn get_state(self) -> &'static str {
    match self {
      Self::Done => "done",
      Self::Failed => "failed",
      Self::Cancelled => "cancelled",
    }
  }

  /// Returns the ending whose state is `state`, if it is one.
  pub fn find(state: &str) -> Option<Self> {
    Self::LIST.into_iter().find(|ending| ending.get_state() == state)
  }
}

use crate::save::game_save_load_report::GameSaveLoadReport;

/// What a load did with the save it read: put it in place of the game played, or opened it from its spawn as a new
/// session, whose opening goes on after the answer and logs what the load says of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadOutcome {
  Loaded(GameSaveLoadReport),
  Opening {
    name: String,
    backup_reason: Option<String>,
  },
}

impl GameLoadOutcome {
  /// Describes the load as a console answer's lines: what was done first, as a toast shows it alone, then what the load
  /// says of it.
  pub(crate) fn describe(&self) -> Vec<String> {
    match self {
      Self::Loaded(loaded) => loaded.describe(),
      Self::Opening { name, backup_reason } => std::iter::once(format!("Opening '{name}' from its spawn"))
        .chain(GameSaveLoadReport::describe_backup(backup_reason.as_deref()))
        .collect(),
    }
  }
}

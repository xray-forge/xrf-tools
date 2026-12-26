use crate::save::game_save_load_report::GameSaveLoadReport;

/// Outcome of a load: restored into the running game, or opening from its spawn as a new session. The answer does not
/// wait for the opening, which logs its own result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GameLoadOutcome {
  Loaded(GameSaveLoadReport),
  Opening {
    name: String,
    backup_reason: Option<String>,
  },
}

impl GameLoadOutcome {
  /// Describes the load in console lines. The first line says what was done, and a toast shows only that line.
  pub(crate) fn describe(&self) -> Vec<String> {
    match self {
      Self::Loaded(loaded) => loaded.describe(),
      Self::Opening { name, backup_reason } => std::iter::once(format!("Opening '{name}' from its spawn"))
        .chain(GameSaveLoadReport::describe_backup(backup_reason.as_deref()))
        .collect(),
    }
  }
}

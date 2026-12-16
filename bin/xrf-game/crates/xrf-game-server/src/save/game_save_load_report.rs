use crate::save::file::game_save_proof::GameSaveProof;

/// A save put in place of the game played: its name, the tick the game went back to, and what the load says of it: how
/// its origin differs from the game's, what the tolerant read skipped, defaulted or dropped, what its digest says, and
/// why its backup was read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameSaveLoadReport {
  /// The name it is shown by.
  pub(crate) name: String,
  pub(crate) tick: u64,
  pub(crate) differences: Vec<String>,
  pub(crate) notes: Vec<String>,
  pub(crate) proof: GameSaveProof,
  pub(crate) backup_reason: Option<String>,
}

impl GameSaveLoadReport {
  /// Describes the load as a console answer's lines: what was loaded first, as a toast shows it alone, then why the
  /// backup was read, each difference and each note.
  pub(crate) fn describe(&self) -> Vec<String> {
    let unproven: &str = if self.differences.is_empty() {
      "a build with uncommitted changes proves none"
    } else {
      "its origin differs"
    };
    let digest: String = match self.proof {
      GameSaveProof::Proven => String::from("its digest proven"),
      GameSaveProof::Kept => format!("its digest kept, unproven as {unproven}"),
      GameSaveProof::Parted => format!("its digest parted, as {unproven}"),
    };

    std::iter::once(format!("Loaded '{}' at tick {}, {digest}", self.name, self.tick))
      .chain(Self::describe_backup(self.backup_reason.as_deref()))
      .chain(self.differences.iter().cloned())
      .chain(self.notes.iter().cloned())
      .collect()
  }

  /// Describes why a save's backup was read in place of it, when it was.
  pub(crate) fn describe_backup(reason: Option<&str>) -> Option<String> {
    reason.map(|reason| format!("Read from its backup: {reason}"))
  }
}

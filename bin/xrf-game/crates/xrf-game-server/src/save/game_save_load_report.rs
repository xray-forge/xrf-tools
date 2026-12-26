use crate::save::file::game_save_proof::GameSaveProof;

/// Report of a save restored into the running game.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameSaveLoadReport {
  /// Name the save is shown by.
  pub(crate) name: String,
  pub(crate) tick: u64,
  pub(crate) differences: Vec<String>,
  pub(crate) notes: Vec<String>,
  pub(crate) proof: GameSaveProof,
  pub(crate) backup_reason: Option<String>,
}

impl GameSaveLoadReport {
  /// Describes the load in console lines. The first line names the save, and a toast shows only that line.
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

  /// Describes the reason the backup was read in place of the save, if it was.
  pub(crate) fn describe_backup(reason: Option<&str>) -> Option<String> {
    reason.map(|reason| format!("Read from its backup: {reason}"))
  }
}

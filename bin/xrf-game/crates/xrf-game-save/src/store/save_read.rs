use crate::file::save_file::SaveFile;

/// Save read from its directory, or its backup.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveRead {
  pub file: SaveFile,
  /// Error of the save itself when its backup, the previous save in the slot, was read instead.
  pub backup_reason: Option<String>,
}

use crate::file::save_file::SaveFile;

/// A save read from its directory, and whether its backup stood in for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveRead {
  pub file: SaveFile,
  /// Why the save itself did not read, when its backup was read instead: the previous save under that name.
  pub backup_reason: Option<String>,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Request to unpack archives into a directory.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchivesUnpackRequest {
  /// Archive or directory of archives to read.
  pub from: PathBuf,
  /// Directory to write the contents into.
  pub destination: PathBuf,
  /// Whether existing files may be replaced; otherwise the run refuses before writing.
  pub is_forced: bool,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Request to extract a directory of the open subject.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchivesExtractRequest {
  pub session_id: SessionId,
  /// Directory inside the opened tree to extract; an empty prefix extracts everything.
  pub prefix: String,
  /// Directory to write the contents into.
  pub destination: PathBuf,
  /// Whether existing files may be replaced; otherwise the run refuses before writing.
  pub is_forced: bool,
}

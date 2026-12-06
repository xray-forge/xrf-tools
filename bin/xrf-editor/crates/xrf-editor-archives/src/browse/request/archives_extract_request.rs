use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_editor_core::session::SessionId;

/// Directory extraction request for whichever subject the explorer has open.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchivesExtractRequest {
  pub session_id: SessionId,
  /// Directory inside the opened tree to extract. An empty prefix means everything.
  pub prefix: String,
  /// Directory to write the contents into.
  pub destination: PathBuf,
  /// Whether files the run writes may replace those already there; unforced, the run refuses before writing.
  pub is_forced: bool,
}

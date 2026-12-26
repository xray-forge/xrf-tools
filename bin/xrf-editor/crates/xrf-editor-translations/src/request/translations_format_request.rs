use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Request to format translation sources or check their format.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationsFormatRequest {
  /// Project directory to format.
  pub directory: PathBuf,
  /// Line endings to write, or null to keep each file's own.
  pub line_endings: Option<String>,
}

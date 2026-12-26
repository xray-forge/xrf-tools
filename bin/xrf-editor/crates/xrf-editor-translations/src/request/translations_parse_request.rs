use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_translation::TranslationLanguage;
use xrf_vfs::XrayRoots;

/// Request to import XML string tables.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationsParseRequest {
  /// Trees holding the XML tables, loose or archived.
  pub roots: XrayRoots,
  /// Language of every imported entry; `all` is refused.
  pub language: TranslationLanguage,
  /// Scope inside those trees, or null to detect it.
  pub prefix: Option<String>,
  /// Directory the JSON sources are written to; existing ones are merged.
  pub output_directory: PathBuf,
  /// File name of the only table to import, or null for every table in the scope.
  pub file: Option<String>,
  /// Whether imported text replaces existing text that differs.
  pub is_overwrite: bool,
  /// Whether to report the changes without writing them.
  pub is_dry_run: bool,
}

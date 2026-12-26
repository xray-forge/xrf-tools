use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use xrf_translation::TranslationLanguage;
use xrf_vfs::XrayRoots;

/// Request to build string tables.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationsBuildRequest {
  /// Trees to read the sources from.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
  /// Language to build, or `all`.
  pub language: TranslationLanguage,
  /// Host directory the string tables are written to.
  pub output_directory: PathBuf,
  /// Whether entries are sorted within each table.
  pub is_sorted: bool,
}

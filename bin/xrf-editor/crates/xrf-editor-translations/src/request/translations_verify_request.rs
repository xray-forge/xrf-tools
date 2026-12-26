use serde::{Deserialize, Serialize};
use xrf_translation::TranslationLanguage;
use xrf_vfs::XrayRoots;

/// Request to verify translations.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub(crate) struct TranslationsVerifyRequest {
  /// Trees to search, each with its mount mode.
  pub roots: XrayRoots,
  /// Scope inside those trees, or null for all of them.
  pub prefix: Option<String>,
  /// Language to check, or `all`.
  pub language: TranslationLanguage,
}

use serde::{Deserialize, Serialize};

/// Completeness of one language in one file.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationVerifyLanguageSummary {
  /// Path of the source, as the project addresses it.
  pub file: String,
  pub language: String,
  /// Ids in the file, equal for all its languages.
  pub checked: u32,
  /// Ids without text in this language, an explicit `null` included.
  pub missing: u32,
}

use serde::{Deserialize, Serialize};

/// Totals of one language's build.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationBuildLanguageSummary {
  pub language: String,
  /// String tables written for this language, one per source.
  pub files: u32,
  /// Entries written to the tables, with an id counted once per file and untranslated ids included.
  pub entries: u32,
}

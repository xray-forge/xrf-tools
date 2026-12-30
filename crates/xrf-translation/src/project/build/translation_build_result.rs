use std::time::Duration;

use serde::Serialize;
use xrf_collections::OrderedMap;
use xrf_job::JobOutcome;

use crate::project::build::translation_build_language_summary::TranslationBuildLanguageSummary;

/// Totals of a build over every language.
#[derive(Debug, Default, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationBuildResult {
  /// Whether the run compiled every source or was cancelled between them.
  pub outcome: JobOutcome,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Sources read.
  pub sources: u32,
  /// String tables written, over every language.
  pub files: u32,
  /// Totals per language, in build order.
  pub languages: Vec<TranslationBuildLanguageSummary>,
  #[serde(skip_serializing)]
  #[cfg_attr(feature = "typescript-bindings", specta(skip))]
  language_index: OrderedMap<String, usize>,
}

impl TranslationBuildResult {
  pub fn new() -> Self {
    Self::default()
  }

  /// Records one written string table of a language.
  pub(crate) fn record_built_file(&mut self, language: &str, entries: u32) {
    self.files += 1;

    match self.language_index.get(language) {
      Some(&index) => {
        let summary: &mut TranslationBuildLanguageSummary = &mut self.languages[index];

        summary.files += 1;
        summary.entries += entries;
      }
      None => {
        self.language_index.insert(language.to_owned(), self.languages.len());
        self.languages.push(TranslationBuildLanguageSummary {
          language: language.to_owned(),
          files: 1,
          entries,
        });
      }
    }
  }
}

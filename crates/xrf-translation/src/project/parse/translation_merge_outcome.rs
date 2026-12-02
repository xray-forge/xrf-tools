use crate::project::parse::translation_parse_stats::TranslationParseStats;

/// What merging one string table into one JSON source changed.
#[derive(Debug, Default)]
pub(crate) struct TranslationMergeOutcome {
  pub inserted: u32,
  pub filled: u32,
  pub unchanged: u32,
  pub conflicted: u32,
  pub placeholders_added: u32,
}

impl TranslationMergeOutcome {
  /// Add this merge's counts to a run's stats.
  pub(crate) fn record(&self, stats: &mut TranslationParseStats) {
    stats.entries_inserted += self.inserted;
    stats.entries_filled += self.filled;
    stats.entries_unchanged += self.unchanged;
    stats.entries_conflicted += self.conflicted;
    stats.placeholders_added += self.placeholders_added;
  }
}

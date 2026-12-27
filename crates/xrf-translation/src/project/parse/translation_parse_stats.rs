use serde::{Deserialize, Serialize};

/// Counts of one import run.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationParseStats {
  /// String tables read.
  pub files_read: u32,
  /// JSON sources created.
  pub files_created: u32,
  /// JSON sources the merge changed.
  pub files_updated: u32,
  /// JSON sources the merge did not change.
  pub files_unchanged: u32,
  /// Files not imported, because they are unreadable, are not string tables, hold no entries, or their existing source
  /// cannot be read.
  pub files_skipped: u32,
  /// Entries read from the XML, before merging.
  pub entries_read: u32,
  /// Ids that had neither text nor `null` in this language.
  pub entries_inserted: u32,
  /// `null` entries replaced with text.
  pub entries_filled: u32,
  /// Ids whose text already matched.
  pub entries_unchanged: u32,
  /// Ids whose existing text differed, kept unless the run overwrites.
  pub entries_conflicted: u32,
  /// `null` entries added for languages a file carries and a record lacked.
  pub placeholders_added: u32,
}

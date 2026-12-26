use xrf_collections::BTreeSet;

use crate::json::translation_json_canon::TranslationJsonCanon;
use crate::project::parse::translation_merge_outcome::TranslationMergeOutcome;
use crate::project::parse::translation_merge_result::TranslationMergeResult;
use crate::text::translation_entry::TranslationEntry;
use crate::text::translation_json::TranslationJson;
use crate::text::translation_variant::TranslationVariant;
use crate::xml::translation_table_entry::TranslationTableEntry;

/// Merger of one language's string table into a JSON source.
pub(crate) struct TranslationMerger;

impl TranslationMerger {
  /// Merges one language's entries into `existing`, which is empty for a new file.
  ///
  /// An id missing from the XML keeps its JSON text. Existing text that differs is a conflict: it is counted, and kept
  /// unless `is_overwrite`, since it may be a translator's edit.
  pub(crate) fn merge(
    existing: TranslationJson,
    incoming: &[TranslationTableEntry],
    language: &str,
    is_overwrite: bool,
  ) -> TranslationMergeResult {
    let mut merged: TranslationJson = existing;
    let mut outcome: TranslationMergeOutcome = TranslationMergeOutcome::default();

    for TranslationTableEntry { id, text } in incoming {
      let value: TranslationVariant = TranslationVariant::from_table_text(text);
      let entry: &mut TranslationEntry = merged.entry(id.clone()).or_default();

      match entry.get(language) {
        // The id is new to this file, or the file never carried this language for it.
        None => {
          outcome.inserted += 1;
          entry.insert(language.to_owned(), Some(value));
        }
        // A `null` waiting for a translation.
        Some(None) => {
          outcome.filled += 1;
          entry.insert(language.to_owned(), Some(value));
        }
        Some(Some(present)) => {
          // Compared as single lines, because an array and the string it builds to are the same text. Otherwise a
          // second import would conflict with the arrays the first one wrote.
          if present.to_single_line() == value.to_single_line() {
            outcome.unchanged += 1;
          } else {
            outcome.conflicted += 1;

            if is_overwrite {
              entry.insert(language.to_owned(), Some(value));
            }
          }
        }
      }
    }

    outcome.placeholders_added = Self::add_placeholders(&mut merged);

    // The caller compares the rendered bytes to see whether the file changed, which also covers its formatting.
    TranslationJsonCanon::sort(&mut merged);

    TranslationMergeResult { json: merged, outcome }
  }

  /// Gives every record an explicit `null` for each language the file carries and the record lacks.
  ///
  /// Languages the file does not carry are left out; `TranslationInitializer` adds all supported ones.
  fn add_placeholders(document: &mut TranslationJson) -> u32 {
    let languages: BTreeSet<String> = document
      .values()
      .flat_map(|entry| entry.keys().cloned())
      .collect::<BTreeSet<String>>();

    let mut added: u32 = 0;

    for entry in document.values_mut() {
      for language in &languages {
        if !entry.contains_key(language) {
          added += 1;
          entry.insert(language.clone(), None);
        }
      }
    }

    added
  }
}

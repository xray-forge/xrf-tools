use serde::Serialize;
use xrf_collections::BTreeMap;

/// Counts collected by a `dialog info` sweep.
///
/// They test what the reader assumes: phrases nearly always sit in a `phrase_list`, a dialog may declare none, and
/// `DialogElementKind` covers every element.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogSweepStats {
  pub files: usize,
  pub unreadable_files: usize,
  pub archived_files: usize,
  pub dialogs: usize,
  pub phrases: usize,
  pub dialogs_without_phrases: usize,
  pub dialogs_with_priority: usize,
  pub phrases_outside_phrase_list: usize,
  pub phrases_without_text: usize,
  pub final_phrases: usize,
  pub links: usize,
  pub largest_dialog_phrases: usize,
  pub largest_dialog_id: Option<String>,
  pub encodings: BTreeMap<String, usize>,
  pub dialog_elements: BTreeMap<String, usize>,
  pub phrase_elements: BTreeMap<String, usize>,
}

impl DialogSweepStats {
  /// Adds one to the count of `key` in `map`.
  pub(crate) fn count(map: &mut BTreeMap<String, usize>, key: impl Into<String>) {
    *map.entry(key.into()).or_default() += 1;
  }
}

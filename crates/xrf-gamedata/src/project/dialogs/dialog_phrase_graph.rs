use xrf_collections::HashSet;
use xrf_dialog::{Dialog, DialogElementKind, DialogPhrase};

/// Phrase graph of one dialog, as `CPhraseDialog::load_shared` builds it.
///
/// The engine reads only the phrases inside `phrase_list`, uses the first one with an id, and walks every `next` from
/// phrase `0`, adding each id once. A dialog without a phrase list is built by its `init_func` instead.
pub(crate) struct DialogPhraseGraph<'a> {
  dialog: &'a Dialog,
  listed: Vec<&'a DialogPhrase>,
}

impl<'a> DialogPhraseGraph<'a> {
  pub(crate) fn new(dialog: &'a Dialog) -> Self {
    Self {
      dialog,
      listed: dialog
        .get_phrases()
        .iter()
        .filter(|phrase| phrase.is_in_phrase_list())
        .collect(),
    }
  }

  /// Returns whether the dialog lists no phrases, so its `init_func` builds it.
  pub(crate) fn is_scripted(&self) -> bool {
    self.listed.is_empty()
  }

  /// Returns whether the dialog names an `init_func`.
  pub(crate) fn has_init_func(&self) -> bool {
    !self.dialog.list_values_of(DialogElementKind::InitFunc).is_empty()
  }

  /// Finds the listed phrase the engine uses for an id: the first with it.
  pub(crate) fn find(&self, id: &str) -> Option<&'a DialogPhrase> {
    self.listed.iter().copied().find(|phrase| phrase.get_id() == id)
  }

  /// Returns the phrases the engine loads, in the order it reaches them from phrase `0`; empty without phrase `0`.
  pub(crate) fn list_reached(&self) -> Vec<&'a DialogPhrase> {
    let mut reached: Vec<&'a DialogPhrase> = Vec::new();
    let mut seen: HashSet<&'a str> = HashSet::new();
    let mut pending: Vec<&'a DialogPhrase> = self.find(Dialog::ENTRY_PHRASE_ID).into_iter().collect();

    // Depth first, like the engine's recursion. An added id is not walked again, which ends cycles.
    while let Some(phrase) = pending.pop() {
      if !seen.insert(phrase.get_id()) {
        continue;
      }

      reached.push(phrase);
      pending.extend(phrase.list_next().into_iter().rev().filter_map(|next| self.find(next)));
    }

    reached
  }

  /// Returns the ids of listed phrases that phrase `0` does not reach, each once, in list order.
  pub(crate) fn list_unreached_ids(&self, reached: &[&'a DialogPhrase]) -> Vec<&'a str> {
    let mut seen: HashSet<&'a str> = reached.iter().map(|phrase| phrase.get_id()).collect();

    self
      .listed
      .iter()
      .map(|phrase| phrase.get_id())
      .filter(|id| seen.insert(id))
      .collect()
  }
}

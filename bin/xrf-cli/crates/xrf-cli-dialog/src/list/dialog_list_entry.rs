use serde::Serialize;
use xrf_dialog::{Dialog, DialogElementDescriptor, DialogOffer, DialogPhrase, DialogProjectFile, DialogTextLanguage};

/// Dialog in a list, with what decides whether it is offered.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogListEntry {
  pub id: String,
  /// Logical path of the file that declares it.
  pub logical_path: String,
  /// Selection priority, which orders the topic list.
  pub priority: Option<i32>,
  pub phrases: usize,
  /// Translation key of the entry phrase, which the topic list shows for the dialog.
  pub caption_key: Option<String>,
  /// Text of the entry phrase in the report's language.
  pub caption: Option<String>,
  /// Dialog-level elements: the info conditions and preconditions of its offer, and its init function.
  pub elements: Vec<DialogElementDescriptor>,
  /// Every way the profile offers the dialog to the actor; empty when the list is not limited to one.
  pub offers: Vec<DialogOffer>,
}

impl DialogListEntry {
  pub(crate) fn new(
    file: &DialogProjectFile,
    dialog: &Dialog,
    text: Option<DialogTextLanguage<'_>>,
    offers: Vec<DialogOffer>,
  ) -> Self {
    let caption_key: Option<String> = dialog
      .get_entry_phrase()
      .and_then(DialogPhrase::get_text)
      .map(str::to_owned);

    Self {
      id: dialog.get_id().to_owned(),
      logical_path: file.get_logical_path().to_owned(),
      priority: dialog.get_priority(),
      phrases: dialog.get_phrases().len(),
      caption: caption_key
        .as_deref()
        .and_then(|key| text.and_then(|text| text.resolve(key))),
      caption_key,
      elements: dialog.get_elements().iter().map(Into::into).collect(),
      offers,
    }
  }
}

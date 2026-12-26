use serde::{Deserialize, Serialize};

use crate::conversation::dialog::Dialog;
use crate::project::descriptor::dialog_element_descriptor::DialogElementDescriptor;
use crate::project::descriptor::dialog_phrase_descriptor::DialogPhraseDescriptor;
use crate::project::text::dialog_text_language::DialogTextLanguage;

/// Whole dialog: its own elements and every phrase.
///
/// Repeats the logical path and id it was requested by, so a late response cannot be taken for another dialog.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogDescriptor {
  /// Logical path of the declaring file, as the project keys it.
  pub logical_path: String,
  pub id: String,
  /// Selection priority, negative for a dialog meant to sort last.
  pub priority: Option<i32>,
  /// The dialog's own elements, such as preconditions, info conditions and `init_func`, without the phrases.
  pub elements: Vec<DialogElementDescriptor>,
  /// Language the phrase text was resolved in.
  pub language: Option<String>,
  /// Phrases in document order.
  ///
  /// Empty for a dialog that builds its phrases from script at runtime, such as `dm_traveler_dialog`.
  pub phrases: Vec<DialogPhraseDescriptor>,
}

impl DialogDescriptor {
  /// Describes the dialog of the file at `logical_path`, resolving its lines when `text` is given.
  pub fn new(logical_path: impl Into<String>, dialog: &Dialog, text: Option<DialogTextLanguage<'_>>) -> Self {
    Self {
      logical_path: logical_path.into(),
      id: dialog.get_id().to_owned(),
      priority: dialog.get_priority(),
      elements: dialog.get_elements().iter().map(Into::into).collect(),
      language: text.map(|text| text.get_language().to_owned()),
      phrases: dialog
        .get_phrases()
        .iter()
        .map(|phrase| DialogPhraseDescriptor::new(phrase, text))
        .collect(),
    }
  }
}

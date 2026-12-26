use serde::{Deserialize, Serialize};

use crate::conversation::dialog_phrase::DialogPhrase;
use crate::project::descriptor::dialog_element_descriptor::DialogElementDescriptor;
use crate::project::text::dialog_text_language::DialogTextLanguage;

/// Phrase of a dialog, with its line resolved.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogPhraseDescriptor {
  /// Id within the dialog, referenced by `next`; the entry phrase is `0`.
  pub id: String,
  /// Translation key of the line, absent when a `script_text` call builds the line.
  pub text_key: Option<String>,
  /// Line in the language the dialog was described for.
  pub text: Option<String>,
  /// Whether selecting this phrase ends the conversation.
  pub is_final: bool,
  /// Whether a `phrase_list` holds the phrase, and not its dialog directly; an insertion must use the same form.
  pub is_in_phrase_list: bool,
  /// Ids of the phrases that may follow, in the order the player sees them.
  pub next: Vec<String>,
  /// Every child element in document order, including those the other fields hold.
  pub elements: Vec<DialogElementDescriptor>,
}

impl DialogPhraseDescriptor {
  /// Describes a phrase, resolving its line when `text` is given.
  pub fn new(phrase: &DialogPhrase, text: Option<DialogTextLanguage<'_>>) -> Self {
    let text_key: Option<String> = phrase.get_text().map(str::to_owned);

    Self {
      id: phrase.get_id().to_owned(),
      // A `script_text` phrase has no key and builds its line at runtime, so a lookup would wrongly report it as
      // untranslated.
      text: text_key
        .as_deref()
        .and_then(|key| text.and_then(|text| text.resolve(key))),
      text_key,
      is_final: phrase.is_final(),
      is_in_phrase_list: phrase.is_in_phrase_list(),
      next: phrase.list_next().into_iter().map(str::to_owned).collect(),
      elements: phrase.get_elements().iter().map(Into::into).collect(),
    }
  }
}

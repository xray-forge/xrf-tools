use crate::project::text::dialog_text_index::DialogTextIndex;

/// One language of a text index.
#[derive(Clone, Copy, Debug)]
pub struct DialogTextLanguage<'a> {
  pub(super) index: &'a DialogTextIndex,
  pub(super) language: &'a str,
}

impl DialogTextLanguage<'_> {
  /// Returns the language lines are resolved in.
  pub fn get_language(&self) -> &str {
    self.language
  }

  /// Returns the line of a key, or `None` when this language has no text for it.
  pub fn resolve(&self, key: &str) -> Option<String> {
    self.index.resolve(key, self.language)
  }
}

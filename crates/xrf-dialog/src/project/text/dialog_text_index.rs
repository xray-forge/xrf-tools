use xrf_collections::HashMap;
use xrf_translation::{TranslationEntry, TranslationProjectDescriptor, TranslationVariant};

use crate::project::text::dialog_text_language::DialogTextLanguage;

/// Every translation key of a project's text tree, merged from all its files.
///
/// A phrase names only a key, never a file. A key two files define resolves to the last one read, as
/// `CStringTable::Load` leaves it in the engine's table; the translation reader reports the duplicate.
#[derive(Debug, Default)]
pub struct DialogTextIndex {
  languages: Vec<String>,
  entries: HashMap<String, TranslationEntry>,
}

impl DialogTextIndex {
  /// Merges the files of a translation project into one index.
  pub fn from_descriptor(descriptor: &TranslationProjectDescriptor) -> Self {
    let mut entries: HashMap<String, TranslationEntry> = HashMap::new();

    for file in descriptor.files.values() {
      for (id, languages) in &file.entries {
        // A later file replaces the whole entry, as in the engine. Merging per language would make a row neither file
        // holds.
        entries.insert(id.clone(), languages.clone());
      }
    }

    Self {
      languages: descriptor.languages.clone(),
      entries,
    }
  }

  /// Returns the languages of the text tree, in discovery order.
  pub fn get_languages(&self) -> &[String] {
    &self.languages
  }

  /// Returns the language used when a caller names none: the first of the tree, since a project may not ship `eng`.
  pub fn get_default_language(&self) -> Option<&str> {
    self.languages.first().map(String::as_str)
  }

  /// Returns whether the tree holds a language.
  pub fn has_language(&self, language: &str) -> bool {
    self.languages.iter().any(|known| known == language)
  }

  /// Returns the line of a key in one language, as the engine would show it.
  ///
  /// Gives `None` for an unknown key, for a key the language has no row for, and for a row set to null.
  pub fn resolve(&self, key: &str, language: &str) -> Option<String> {
    self
      .entries
      .get(key)?
      .get(language)?
      .as_ref()
      .map(TranslationVariant::to_single_line)
  }

  /// Returns whether the tree defines a key in any language.
  ///
  /// A key defined nowhere is a broken reference; one defined only in other languages is untranslated.
  pub fn contains_key(&self, key: &str) -> bool {
    self.entries.contains_key(key)
  }

  /// Returns the number of distinct keys, zero when no text tree was found.
  pub fn len(&self) -> usize {
    self.entries.len()
  }

  pub fn is_empty(&self) -> bool {
    self.entries.is_empty()
  }

  /// Returns this index narrowed to one language, or `None` when the tree does not hold it.
  pub fn in_language<'a>(&'a self, language: &'a str) -> Option<DialogTextLanguage<'a>> {
    self
      .has_language(language)
      .then_some(DialogTextLanguage { index: self, language })
  }
}

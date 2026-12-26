use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayDirectoryListing, XraySearch};

use crate::language::translation_language::TranslationLanguage;
use crate::project::describe::translation_gamedata_reader::TranslationGamedataReader;
use crate::project::describe::translation_project_mode::TranslationProjectMode;

/// Prefix one import run reads under, after every fallback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedParseScope {
  prefix: String,
}

impl ResolvedParseScope {
  /// Finds the directory of one language's string tables under the mounted roots.
  ///
  /// A caller may name the root of an installation or mod, the text root inside it, or the language directory:
  ///
  /// 1. An explicit prefix is used as given.
  /// 2. Without one, the gamedata text prefix is used when the roots have it, else the root.
  /// 3. A child directory named exactly like the language is then entered, as in `CStringTable::FillLanguageToken`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the resolved scope still holds directories of other languages, because their tables
  /// would all be imported as the declared one.
  pub(crate) fn resolve(search: &XraySearch, prefix: Option<&str>, language: TranslationLanguage) -> XrfResult<Self> {
    let language_name: String = language.to_string();

    let mut prefix: String = match prefix {
      Some(prefix) => prefix.to_owned(),
      None => Self::default_prefix(search),
    };

    if Self::has_child_directory(search, &prefix, &language_name) {
      prefix = Self::join(&prefix, &language_name);
    }

    let foreign: Vec<String> = Self::foreign_language_directories(search, &prefix, &language_name);

    if !foreign.is_empty() {
      return Err(XrfError::invalid(format!(
        "Translations at '{}' hold other languages ({}), so reading them all as '{language_name}' would file \
         them under the wrong language. Name one language's directory with --prefix, or run once per language.",
        Self::display_prefix(&prefix),
        foreign.join(", "),
      )));
    }

    Ok(Self { prefix })
  }

  pub(crate) fn prefix(&self) -> &str {
    &self.prefix
  }

  /// Returns the scope's name for messages, where an empty prefix is the root.
  pub(crate) fn describe(&self) -> String {
    Self::display_prefix(&self.prefix)
  }

  /// Returns the gamedata text prefix when that directory exists, or the root for a caller that mounted the text
  /// directory itself.
  fn default_prefix(search: &XraySearch) -> String {
    let gamedata: &str = TranslationProjectMode::Gamedata.get_prefix();

    if search
      .list_children(gamedata)
      .is_ok_and(|listing: XrayDirectoryListing| !listing.is_empty())
    {
      return gamedata.to_owned();
    }

    String::new()
  }

  fn has_child_directory(search: &XraySearch, prefix: &str, name: &str) -> bool {
    search.list_children(prefix).is_ok_and(|listing| {
      listing
        .directories
        .iter()
        .any(|directory| directory.eq_ignore_ascii_case(name))
    })
  }

  /// Lists the directories under the scope named after a language other than the one being read.
  ///
  /// `map_desc` is skipped by name, as the engine does.
  fn foreign_language_directories(search: &XraySearch, prefix: &str, language_name: &str) -> Vec<String> {
    let Ok(listing) = search.list_children(prefix) else {
      return Vec::new();
    };

    listing
      .directories
      .into_iter()
      .filter(|directory| {
        !directory.eq_ignore_ascii_case(TranslationGamedataReader::MAP_DESC_DIRECTORY)
          && !directory.eq_ignore_ascii_case(language_name)
          && TranslationLanguage::from_str_single(directory).is_ok()
      })
      .collect()
  }

  fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
      return name.to_owned();
    }

    format!("{prefix}\\{name}")
  }

  fn display_prefix(prefix: &str) -> String {
    if prefix.is_empty() {
      String::from("<root>")
    } else {
      prefix.to_owned()
    }
  }
}

use std::fmt;
use std::path::Path;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::text::translation_entry::TranslationEntry;
use crate::text::translation_json::TranslationJson;

/// Reader of multi-language translation sources.
///
/// Refuses a repeated id or language, unlike the XML reader, because in an authored file a repeat is a mistake.
pub(crate) struct TranslationJsonReader;

impl TranslationJsonReader {
  /// Reads one source from a host path; bytes read through the VFS go to [`Self::parse`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, is not valid JSON, or repeats an id or a language.
  pub(crate) fn read(path: &Path) -> XrfResult<TranslationJson> {
    Self::parse(&format_path(path).to_string(), &xrf_fs::read(path)?)
  }

  /// Parses the bytes of a source; `subject` only names the file in errors.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes are not valid JSON or repeat an id or a language.
  pub(crate) fn parse(subject: &str, data: &[u8]) -> XrfResult<TranslationJson> {
    serde_json::from_slice::<UniqueTranslationJson>(data)
      .map(|json| json.0)
      .map_err(|error| XrfError::invalid(format!("Failed to parse translation JSON '{subject}': {error}")))
  }
}

struct UniqueTranslationJson(TranslationJson);

impl<'de> Deserialize<'de> for UniqueTranslationJson {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    deserializer.deserialize_map(UniqueTranslationJsonVisitor)
  }
}

struct UniqueTranslationJsonVisitor;

impl<'de> Visitor<'de> for UniqueTranslationJsonVisitor {
  type Value = UniqueTranslationJson;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("a translation object with unique IDs")
  }

  fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
  where
    A: MapAccess<'de>,
  {
    let mut translations: TranslationJson = Default::default();

    while let Some(id) = map.next_key::<String>()? {
      if translations.contains_key(&id) {
        return Err(A::Error::custom(format!("duplicate translation ID '{id}'")));
      }

      let entry: UniqueTranslationEntry = map.next_value()?;
      translations.insert(id, entry.0);
    }

    Ok(UniqueTranslationJson(translations))
  }
}

struct UniqueTranslationEntry(TranslationEntry);

impl<'de> Deserialize<'de> for UniqueTranslationEntry {
  fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: Deserializer<'de>,
  {
    deserializer.deserialize_map(UniqueTranslationEntryVisitor)
  }
}

struct UniqueTranslationEntryVisitor;

impl<'de> Visitor<'de> for UniqueTranslationEntryVisitor {
  type Value = UniqueTranslationEntry;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("a translation entry with unique language keys")
  }

  fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
  where
    A: MapAccess<'de>,
  {
    let mut entry: TranslationEntry = Default::default();

    while let Some(language) = map.next_key::<String>()? {
      if entry.contains_key(&language) {
        return Err(A::Error::custom(format!(
          "Duplicate translation language: '{language}'"
        )));
      }

      entry.insert(language, map.next_value()?);
    }

    Ok(UniqueTranslationEntry(entry))
  }
}

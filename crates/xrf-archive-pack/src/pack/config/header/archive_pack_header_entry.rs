use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};

/// One `[header]` key and its value, spelled as the engine reads them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchivePackHeaderEntry {
  pub key: String,
  pub value: String,
}

impl ArchivePackHeaderEntry {
  pub fn new(key: &str, value: &str) -> Self {
    Self {
      key: key.to_owned(),
      value: value.to_owned(),
    }
  }

  /// Parses an entry written as `<key>=<value>`, split at the first `=`, so the value may contain more.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an entry with no `=` or an empty key.
  pub fn parse(entry: &str) -> XrfResult<Self> {
    let (key, value) = entry.split_once('=').ok_or_else(|| {
      XrfError::invalid(format!(
        "Header entry '{entry}' is not a <key>=<value> pair. Write it as auto_load=true."
      ))
    })?;
    let key: &str = key.trim();

    if key.is_empty() {
      return Err(XrfError::invalid(format!(
        "Header entry '{entry}' names no key. Write it as auto_load=true."
      )));
    }

    Ok(Self::new(key, value.trim()))
  }
}

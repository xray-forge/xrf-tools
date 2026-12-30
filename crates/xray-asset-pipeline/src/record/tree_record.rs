use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

/// Storage of a record at its tree's root: JSON with sorted entries, one to a line, so a commit shows each changed file
/// and two branches merge by file.
pub(crate) struct TreeRecord;

impl TreeRecord {
  /// Reads the record `name` at `root`; `None` when there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be read, has another `schema`, or is not such a record.
  pub(crate) fn read<T: DeserializeOwned>(root: &Path, name: &str, schema: u32) -> XrfResult<Option<T>> {
    let path: PathBuf = root.join(name);
    let text: String = match xrf_fs::read_to_string(&path) {
      Ok(text) => text,
      Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
      Err(error) => {
        return Err(XrfError::io(
          format!("{} was not read: {error}", format_path(&path)),
          error.kind(),
        ));
      }
    };
    let invalid = |error: serde_json::Error| XrfError::invalid(format!("{} is no record: {error}", format_path(&path)));
    let value: Value = serde_json::from_str(&text).map_err(invalid)?;

    if value.get("schema").and_then(Value::as_u64) != Some(u64::from(schema)) {
      return Err(XrfError::unsupported(format!(
        "{} is not of schema {schema}, the one this version reads",
        format_path(&path)
      )));
    }

    serde_json::from_value(value).map(Some).map_err(invalid)
  }

  /// Writes the record `name` at `root`, unless it already has the same text.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be written.
  pub(crate) fn write(root: &Path, name: &str, text: &str) -> XrfResult {
    let path: PathBuf = root.join(name);

    if xrf_fs::read_to_string(&path).is_ok_and(|current| current == text) {
      return Ok(());
    }

    StagedFile::write_creating_directories(&path, text.as_bytes())
      .map_err(|error| XrfError::io(format!("{} was not written: {error}", format_path(&path)), error.kind()))
  }

  /// Formats a record: the members of `head`, then `entries` under `name`, one to a line.
  ///
  /// # Errors
  ///
  /// Returns an error when a value does not serialize, which cannot happen for a record.
  pub(crate) fn format<K: Serialize, V: Serialize>(
    head: &impl Serialize,
    name: &str,
    entries: &BTreeMap<K, V>,
  ) -> XrfResult<String> {
    let invalid = |error: serde_json::Error| XrfError::serialization(format!("A record did not serialise: {error}"));
    let head: String = serde_json::to_string_pretty(head).map_err(invalid)?;
    // Entries go before the closing brace of the head.
    let mut text: String = head.trim_end_matches("\n}").to_owned();

    text.push_str(&format!(",\n  \"{name}\": {{"));

    for (index, (key, value)) in entries.iter().enumerate() {
      text.push_str(if index == 0 { "\n    " } else { ",\n    " });
      text.push_str(&serde_json::to_string(key).map_err(invalid)?);
      text.push_str(": ");
      text.push_str(&serde_json::to_string(value).map_err(invalid)?);
    }

    text.push_str("\n  }\n}\n");

    Ok(text)
  }
}

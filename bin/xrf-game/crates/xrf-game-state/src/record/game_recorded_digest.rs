use xrf_error::{XrfError, XrfResult};
use xrf_text::UrlBase64;

use crate::state::digest::game_state_digests::GameStateDigests;

/// A state digest as a recording keeps it: the whole state's, as sixteen hexadecimal digits, and the 32-bit value of
/// each field ([`GameStateDigests::get_value`]) in the order the recording's header names them, none in a recording
/// that names no fields. A line holds the values as URL-safe Base64 of their little-endian bytes, four bytes a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRecordedDigest {
  pub(crate) whole: String,
  pub(crate) fields: Vec<u32>,
}

impl GameRecordedDigest {
  /// Bytes a field's value takes in a line.
  const VALUE_BYTES: usize = 4;

  /// Creates the digest `digests` record, the values of the fields `names` in their order; a field the state does not
  /// name records 0.
  pub(crate) fn of(digests: &GameStateDigests, names: &[String]) -> Self {
    Self {
      whole: digests.whole.to_string(),
      fields: names.iter().map(|name| digests.get_value(name).unwrap_or(0)).collect(),
    }
  }

  /// Reads a digest line's `whole` digest and its `fields` values.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for values that are not Base64 of whole 32-bit words.
  pub(crate) fn read(whole: String, fields: &str) -> XrfResult<Self> {
    let bytes: Vec<u8> = UrlBase64::decode(fields)?;
    let (words, rest): (&[[u8; Self::VALUE_BYTES]], &[u8]) = bytes.as_chunks::<{ Self::VALUE_BYTES }>();

    if !rest.is_empty() {
      return Err(XrfError::invalid(format!(
        "its field values are {} bytes, not a whole count of 32-bit values",
        bytes.len()
      )));
    }

    Ok(Self {
      whole,
      fields: words.iter().map(|word| u32::from_le_bytes(*word)).collect(),
    })
  }

  /// Formats the field values as a line holds them; empty for none.
  pub(crate) fn format_fields(&self) -> String {
    let bytes: Vec<u8> = self.fields.iter().flat_map(|value| value.to_le_bytes()).collect();

    UrlBase64::encode(bytes)
  }

  /// Returns the fields `digests` parts from this digest in, by path: those of `names`, the recording's, whose value
  /// differs or which the state does not name, in their order, then those the state names and the recording does not.
  pub(crate) fn find_parted_fields(&self, names: &[String], digests: &GameStateDigests) -> Vec<String> {
    let parted = names
      .iter()
      .zip(&self.fields)
      .filter(|(name, value)| digests.get_value(name) != Some(**value))
      .map(|(name, _)| name.clone());
    let unrecorded = digests
      .fields
      .list_paths()
      .filter(|path| !names.iter().any(|name| name == path))
      .map(String::from);

    parted.chain(unrecorded).collect()
  }
}

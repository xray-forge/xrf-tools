use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GameStateDigests;
use xrf_text::UrlBase64;

/// State digest in a recording: the whole state's, as sixteen hexadecimal digits, and the 32-bit value of each field
/// the header names, in its order. A line holds the values as URL-safe Base64 of their little-endian bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameRecordedDigest {
  pub(crate) whole: String,
  pub(crate) fields: Vec<u32>,
}

impl GameRecordedDigest {
  /// Bytes of a field's value in a line.
  const VALUE_BYTES: usize = 4;

  /// Creates the recorded form of `digests`, with the values of the fields `names` in order. A field the state does not
  /// name records 0.
  pub(crate) fn of(digests: &GameStateDigests, names: &[String]) -> Self {
    Self {
      whole: digests.whole.to_string(),
      fields: names.iter().map(|name| digests.get_value(name).unwrap_or(0)).collect(),
    }
  }

  /// Reads the `whole` digest and the `fields` values of a digest line.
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

  /// Formats the field values for a line; empty for none.
  pub(crate) fn format_fields(&self) -> String {
    let bytes: Vec<u8> = self.fields.iter().flat_map(|value| value.to_le_bytes()).collect();

    UrlBase64::encode(bytes)
  }

  /// Finds the fields in which `digests` differs from this digest, by path. Those of the recording's `names` come
  /// first, then the fields only the state names.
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

use std::borrow::Cow;

use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// How a file's text is stored as bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IniEncoding {
  Utf8,
  /// The engine's and the SDK's text encoding.
  Windows1251,
}

impl IniEncoding {
  /// Decodes a file's bytes, skipping a leading byte order mark some text editors add.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes are not valid in this encoding.
  pub fn decode(self, bytes: &[u8]) -> XrfResult<String> {
    match self {
      Self::Utf8 => XrayEncoding::UTF_8
        .decode(bytes)
        .map_err(|error| XrfError::invalid(format!("INI text is not UTF-8: {error}"))),
      Self::Windows1251 => Ok(XrayEncoding::WINDOWS_1251.decode(bytes)?),
    }
  }

  /// # Errors
  ///
  /// Returns an invalid error for a character this encoding cannot hold.
  pub fn encode(self, text: String) -> XrfResult<Vec<u8>> {
    match self {
      Self::Utf8 => Ok(text.into_bytes()),
      Self::Windows1251 => Ok(XrayEncoding::WINDOWS_1251.encode_owned(text)?),
    }
  }

  /// The bytes `strcmp` orders a name by in this encoding, borrowed where they are the name's own.
  ///
  /// A name the encoding cannot hold keys by its UTF-8 bytes; a write refuses it once encoding the text.
  pub fn encode_sort_key(self, name: &str) -> Cow<'_, [u8]> {
    match self {
      Self::Utf8 => Cow::Borrowed(name.as_bytes()),
      Self::Windows1251 => XrayEncoding::WINDOWS_1251
        .encode_borrowed(name)
        .unwrap_or(Cow::Borrowed(name.as_bytes())),
    }
  }
}

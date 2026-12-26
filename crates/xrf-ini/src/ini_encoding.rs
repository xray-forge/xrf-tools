use std::borrow::Cow;

use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

/// Text encoding of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IniEncoding {
  Utf8,
  /// Encoding of the engine and the SDK.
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

  /// Encodes text into a file's bytes.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a character this encoding cannot hold.
  pub fn encode(self, text: String) -> XrfResult<Vec<u8>> {
    match self {
      Self::Utf8 => Ok(text.into_bytes()),
      Self::Windows1251 => Ok(XrayEncoding::WINDOWS_1251.encode_owned(text)?),
    }
  }

  /// Returns the bytes `strcmp` compares a name by in this encoding.
  ///
  /// A name the encoding cannot hold uses its UTF-8 bytes, and encoding the text later refuses it.
  pub fn encode_sort_key(self, name: &str) -> Cow<'_, [u8]> {
    match self {
      Self::Utf8 => Cow::Borrowed(name.as_bytes()),
      Self::Windows1251 => XrayEncoding::WINDOWS_1251
        .encode_borrowed(name)
        .unwrap_or(Cow::Borrowed(name.as_bytes())),
    }
  }
}

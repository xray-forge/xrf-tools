use std::cmp::Ordering;

use xrf_error::{XrfError, XrfResult};
use xrf_utils::XrayEncoding;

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
  /// Returns an encoding error when the bytes are not valid in this encoding.
  pub fn decode(self, bytes: &[u8]) -> XrfResult<String> {
    match self {
      Self::Utf8 => XrayEncoding::UTF_8
        .decode(bytes)
        .map_err(|error| XrfError::new_encoding_error(format!("INI text is not UTF-8: {error}"))),
      Self::Windows1251 => Ok(XrayEncoding::WINDOWS_1251.decode(bytes)?),
    }
  }

  /// # Errors
  ///
  /// Returns an encoding error for a character this encoding cannot hold.
  pub fn encode(self, text: String) -> XrfResult<Vec<u8>> {
    match self {
      Self::Utf8 => Ok(text.into_bytes()),
      Self::Windows1251 => Ok(XrayEncoding::WINDOWS_1251.encode_owned(text)?),
    }
  }

  /// Orders two names as `strcmp` orders their bytes in this encoding.
  pub fn compare(self, left: &str, right: &str) -> Ordering {
    match self {
      Self::Utf8 => left.cmp(right),
      Self::Windows1251 => match (
        XrayEncoding::WINDOWS_1251.encode(left),
        XrayEncoding::WINDOWS_1251.encode(right),
      ) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        _ => left.cmp(right),
      },
    }
  }
}

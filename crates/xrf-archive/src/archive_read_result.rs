use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_text::XrayEncoding;

/// Text file read for display.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveReadResult {
  /// Name the file was read by.
  pub name: String,
  /// Text decoded from Windows-1251.
  pub content: String,
  /// Unpacked size in bytes, before decoding.
  pub size: u64,
}

impl ArchiveReadResult {
  /// Decodes the bytes of a file as Windows-1251 text.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes are not valid Windows-1251.
  pub fn decode(name: &str, bytes: &[u8], size: u64) -> XrfResult<Self> {
    Ok(Self {
      name: name.into(),
      content: XrayEncoding::WINDOWS_1251.decode(bytes)?,
      size,
    })
  }
}

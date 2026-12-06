use base64::engine::{GeneralPurpose, general_purpose};
use base64::{Engine, alphabet};
use xrf_error::{XrfError, XrfResult};

/// URL-safe Base64 without padding, the one alphabet the workspace writes.
pub struct UrlBase64;

impl UrlBase64 {
  const ENGINE: GeneralPurpose = GeneralPurpose::new(&alphabet::URL_SAFE, general_purpose::NO_PAD);

  /// Encodes bytes, or text as its UTF-8 bytes.
  pub fn encode(bytes: impl AsRef<[u8]>) -> String {
    Self::ENGINE.encode(bytes)
  }

  /// Decodes into bytes.
  pub fn decode(string: &str) -> XrfResult<Vec<u8>> {
    Self::ENGINE
      .decode(string)
      .map_err(|error| XrfError::new_invalid_error(format!("Failed to decode bytes value from base 64: {error}")))
  }

  /// Decodes into text, refusing bytes that are not UTF-8.
  pub fn decode_text(string: &str) -> XrfResult<String> {
    let bytes: Vec<u8> = Self::ENGINE
      .decode(string)
      .map_err(|error| XrfError::new_invalid_error(format!("Failed to decode string value from base 64: {error}")))?;

    String::from_utf8(bytes)
      .map_err(|error| XrfError::new_invalid_error(format!("Decoded base 64 string value is not valid UTF-8: {error}")))
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfError;

  use super::UrlBase64;

  #[test]
  fn decoding_text_rejects_invalid_utf8() {
    assert!(matches!(
      UrlBase64::decode_text("_w"),
      Err(XrfError::Invalid { message }) if message.contains("not valid UTF-8")
    ));
  }

  #[test]
  fn text_round_trips() {
    let original: &str = "\u{041f}\u{0440}\u{0438}\u{0432}\u{0456}\u{0442}";

    assert!(matches!(UrlBase64::decode_text(&UrlBase64::encode(original)), Ok(value) if value == original));
  }
}

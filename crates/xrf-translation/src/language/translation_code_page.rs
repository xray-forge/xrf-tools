use xrf_text::XrayEncoding;

/// Checks of the characters a code page can hold.
pub(crate) struct TranslationCodePage;

impl TranslationCodePage {
  /// Finds the first character `encoding` cannot represent.
  pub(crate) fn find_unencodable(value: &str, encoding: XrayEncoding) -> Option<char> {
    // Almost every value fits, so one check of the whole value skips the search by character.
    if encoding.can_encode(value) {
      return None;
    }

    value
      .chars()
      .find(|character| !encoding.can_encode(character.encode_utf8(&mut [0; 4])))
  }

  /// Describes a character by itself and its code point, since it may be invisible.
  pub(crate) fn describe(character: char) -> String {
    format!("'{character}' (U+{:04X})", character as u32)
  }
}

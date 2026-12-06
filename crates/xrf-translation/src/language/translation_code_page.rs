use xrf_utils::XrayEncoding;

/// What a code page can hold, asked by the build, both writers and edit validation of a language's own.
pub(crate) struct TranslationCodePage;

impl TranslationCodePage {
  /// The first character `encoding` cannot represent, or none when it holds the whole value.
  pub(crate) fn find_unencodable(value: &str, encoding: XrayEncoding) -> Option<char> {
    // One pass over the value first, because almost every value is writable and needs no per-character search.
    if encoding.can_encode(value) {
      return None;
    }

    value
      .chars()
      .find(|character| !encoding.can_encode(character.encode_utf8(&mut [0; 4])))
  }

  /// How a refusal names a character: itself and its code point, since the one a code page lacks is often one a
  /// reader cannot see.
  pub(crate) fn describe(character: char) -> String {
    format!("'{character}' (U+{:04X})", character as u32)
  }
}

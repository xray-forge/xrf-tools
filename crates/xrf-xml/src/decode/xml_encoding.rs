use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::markup::XmlMarkup;

/// Text encoding of an XML document, read from its declaration before the bytes are text.
pub struct XmlEncoding;

impl XmlEncoding {
  /// Returns the encoding a document's XML declaration names, if it has one.
  ///
  /// The declaration must open the document, after an optional UTF-8 byte order mark, blanks and the comment banners
  /// shipped mods write above it. One quoted inside a comment, in a string, or another instruction such as
  /// `<?xml-stylesheet`, does not count.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the declaration names an unsupported encoding.
  pub fn find_declared(input: &[u8]) -> XrfResult<Option<XrayEncoding>> {
    let Some(label) = Self::find_declaration(input).and_then(Self::find_label) else {
      return Ok(None);
    };

    Ok(Some(Self::from_label(&label)?))
  }

  /// Returns the encoding a label names.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a label no X-Ray encoder covers.
  pub fn from_label(label: &str) -> XrfResult<XrayEncoding> {
    let normalized: String = label
      .chars()
      .filter(|character| character.is_ascii_alphanumeric())
      .flat_map(char::to_lowercase)
      .collect();

    match normalized.as_str() {
      "utf8" => Ok(XrayEncoding::UTF_8),
      "cp1250" | "windows1250" => Ok(XrayEncoding::WINDOWS_1250),
      "cp1251" | "windows1251" => Ok(XrayEncoding::WINDOWS_1251),
      "cp1252" | "windows1252" => Ok(XrayEncoding::WINDOWS_1252),
      _ => Err(XrfError::invalid(format!("Unsupported XML encoding '{label}'"))),
    }
  }

  /// Decodes XML bytes by their declaration, or as UTF-8 without one.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the declared encoding is unsupported or the bytes do not decode.
  pub(crate) fn decode(input: &[u8]) -> XrfResult<String> {
    // Not converted through `From<io::Error>`: that reports an IO failure, as if the file had not been read, while
    // bytes that do not decode are a defect of the document.
    (Self::find_declared(input)?.unwrap_or(XrayEncoding::UTF_8))
      .decode(input)
      .map_err(|error| XrfError::invalid(error.to_string()))
  }

  /// Returns the text between `<?xml` and `?>` of the declaration that opens the document.
  ///
  /// Read by hand, since the parser needs decoded text and the declaration decides the decoding.
  fn find_declaration(input: &[u8]) -> Option<&[u8]> {
    let mut rest: &[u8] = input.strip_prefix(XmlMarkup::UTF8_BYTE_ORDER_MARK).unwrap_or(input);

    loop {
      rest = rest.trim_ascii_start();

      let Some(comment) = rest.strip_prefix(XmlMarkup::COMMENT_START) else {
        break;
      };

      rest = &comment[XmlMarkup::find(comment, XmlMarkup::COMMENT_END)? + XmlMarkup::COMMENT_END.len()..];
    }

    // Matched in any case, since judging the declaration is left to the parser.
    let start: &[u8] = rest.get(..XmlMarkup::DECLARATION_START.len())?;
    let body: &[u8] = &rest[XmlMarkup::DECLARATION_START.len()..];

    if !start.eq_ignore_ascii_case(XmlMarkup::DECLARATION_START) || !body.first().is_some_and(u8::is_ascii_whitespace) {
      return None;
    }

    Some(&body[..XmlMarkup::find(body, XmlMarkup::INSTRUCTION_END)?])
  }

  /// Returns the value of a declaration's `encoding` pseudo-attribute, supported or not.
  fn find_label(declaration: &[u8]) -> Option<String> {
    let declaration: String = String::from_utf8_lossy(declaration).into_owned();
    let mut rest: &str = &declaration;

    loop {
      let (name, value) = rest.split_once('=')?;
      let value: &str = value.trim_start();
      let quote: char = value.chars().next().filter(|quote| matches!(quote, '"' | '\''))?;
      let (value, after) = value[quote.len_utf8()..].split_once(quote)?;

      if name.trim().eq_ignore_ascii_case("encoding") {
        return Some(value.to_owned());
      }

      rest = after;
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_text::XrayEncoding;

  use crate::decode::XmlEncoding;

  #[test]
  fn reads_a_declared_encoding() {
    let input: &[u8] = b"<?xml version=\"1.0\" encoding=\"windows-1251\"?><root/>";

    assert_eq!(
      XmlEncoding::find_declared(input).unwrap(),
      Some(XrayEncoding::WINDOWS_1251)
    );
  }

  #[test]
  fn accepts_single_quotes_and_odd_spacing() {
    let input: &[u8] = b"<?xml version='1.0' encoding = 'cp1250' ?><root/>";

    assert_eq!(
      XmlEncoding::find_declared(input).unwrap(),
      Some(XrayEncoding::WINDOWS_1250)
    );
  }

  #[test]
  fn reports_nothing_when_there_is_no_declaration() {
    assert_eq!(XmlEncoding::find_declared(b"<root/>").unwrap(), None);
    assert_eq!(
      XmlEncoding::find_declared(b"<?xml version=\"1.0\"?><root/>").unwrap(),
      None
    );
  }

  #[test]
  fn refuses_an_encoding_with_no_encoder() {
    let error = XmlEncoding::find_declared(b"<?xml version=\"1.0\" encoding=\"shift_jis\"?><root/>").unwrap_err();

    assert!(error.to_string().contains("Unsupported XML encoding 'shift_jis'"));
  }

  #[test]
  fn normalizes_punctuation_and_case_in_a_label() {
    assert_eq!(
      XmlEncoding::from_label("WINDOWS-1252").unwrap(),
      XrayEncoding::WINDOWS_1252
    );
    assert_eq!(XmlEncoding::from_label("cp_1251").unwrap(), XrayEncoding::WINDOWS_1251);
    assert_eq!(XmlEncoding::from_label("UTF-8").unwrap(), XrayEncoding::UTF_8);
  }

  #[test]
  fn reads_a_declaration_below_a_byte_order_mark_and_comment_banners() {
    let input: &[u8] =
      b"\xEF\xBB\xBF\r\n<!-- ---- banner ---- -->\r\n<!-- second -->\r\n<?xml version=\"1.0\" encoding=\"cp1251\"?>\r\n<root/>";

    assert_eq!(
      XmlEncoding::find_declared(input).unwrap(),
      Some(XrayEncoding::WINDOWS_1251)
    );
  }

  #[test]
  fn reads_a_declaration_however_long_its_prolog() {
    let mut input: Vec<u8> = format!("<!-- {} -->\n", "=".repeat(4096)).into_bytes();

    input.extend_from_slice(b"<?xml version=\"1.0\"");
    input.extend_from_slice(&b" ".repeat(512));
    input.extend_from_slice(b"encoding=\"windows-1250\"?><root/>");

    assert_eq!(
      XmlEncoding::find_declared(&input).unwrap(),
      Some(XrayEncoding::WINDOWS_1250)
    );
  }

  #[test]
  fn ignores_what_only_looks_like_a_declaration() {
    for input in [
      // In a comment, in another processing instruction, or past the start of the document.
      "<!-- <?xml version=\"1.0\" encoding=\"windows-1251\"?> --><root>Привет</root>",
      "<?xml-stylesheet encoding=\"windows-1251\"?><root>Привет</root>",
      "<root><?xml version=\"1.0\" encoding=\"windows-1251\"?></root>",
      "<?xml version=\"1.0\" note=\"encoding=windows-1251\"?><root/>",
      "<!-- unterminated <?xml version=\"1.0\" encoding=\"windows-1251\"?>",
    ] {
      assert_eq!(
        XmlEncoding::find_declared(input.as_bytes()).unwrap(),
        None,
        "for {input}"
      );
    }
  }

  #[test]
  fn reads_the_encoding_whichever_pseudo_attribute_precedes_it() {
    let input: &[u8] = b"<?xml version=\"1.0\" standalone='yes' ENCODING=\"windows-1252\"?><root/>";

    assert_eq!(
      XmlEncoding::find_declared(input).unwrap(),
      Some(XrayEncoding::WINDOWS_1252)
    );
  }
}

use crate::markup::XmlMarkup;

/// Rewrites the constructs X-Ray accepts and XML does not, one byte for one byte.
///
/// The repaired copy is only parsed: its offsets are offsets into the original text, so an edit replaces what the file
/// really holds.
pub(crate) struct XmlRepair;

impl XmlRepair {
  /// Returns a same-length copy of `input` with comment banners, bare ampersands and misplaced declarations
  /// neutralized.
  pub(crate) fn repair(input: &str) -> String {
    let bytes: &[u8] = input.as_bytes();
    let mut repaired: Vec<u8> = bytes.to_vec();
    let mut index: usize = 0;

    while index < bytes.len() {
      if bytes[index..].starts_with(XmlMarkup::COMMENT_START) {
        let body: usize = index + XmlMarkup::COMMENT_START.len();
        let end: usize = XmlMarkup::find_from(bytes, body, XmlMarkup::COMMENT_END).unwrap_or(bytes.len());

        // A comment may not contain `--`, which banners are made of. Every dash of the body is blanked; the terminator
        // is outside it.
        for byte in &mut repaired[body..end] {
          if *byte == b'-' {
            *byte = b'~';
          }
        }

        index = end.saturating_add(XmlMarkup::COMMENT_END.len()).min(bytes.len());

        continue;
      }

      // A declaration must open the document, but the engine skips one anywhere, and shipped mods write banners above
      // it. Blanking with spaces keeps its line breaks, so error positions stay right.
      if index > 0 && Self::is_declaration_at(bytes, index) {
        let end: usize = XmlMarkup::find_from(bytes, index, XmlMarkup::INSTRUCTION_END)
          .map_or(bytes.len(), |end| end + XmlMarkup::INSTRUCTION_END.len());

        for byte in &mut repaired[index..end] {
          if !byte.is_ascii_whitespace() {
            *byte = b' ';
          }
        }

        index = end;

        continue;
      }

      // Translation text is full of bare ampersands, which XML refuses.
      if bytes[index] == b'&' && !Self::is_reference_at(bytes, index) {
        repaired[index] = b'~';
      }

      index += 1;
    }

    // Every substitution writes ASCII bytes over whole characters, so the copy stays UTF-8.
    String::from_utf8(repaired).expect("Repairing XML writes only ASCII bytes")
  }

  /// Returns whether an XML declaration starts at `start`, not another instruction such as `<?xml-stylesheet`.
  fn is_declaration_at(bytes: &[u8], start: usize) -> bool {
    bytes[start..].starts_with(XmlMarkup::DECLARATION_START)
      && bytes
        .get(start + XmlMarkup::DECLARATION_START.len())
        .is_some_and(u8::is_ascii_whitespace)
  }

  /// Returns whether the ampersand at `start` begins something shaped like an entity reference.
  fn is_reference_at(bytes: &[u8], start: usize) -> bool {
    let mut index: usize = start + 1;

    if bytes.get(index) == Some(&b'#') {
      index += 1;
    }

    let name_start: usize = index;

    while let Some(byte) = bytes.get(index) {
      match byte {
        b';' => return index > name_start,
        byte if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-') => index += 1,
        _ => return false,
      }
    }

    false
  }
}

#[cfg(test)]
mod tests {
  use crate::source::xml_repair::XmlRepair;

  #[test]
  fn every_repair_keeps_the_input_length() {
    // The same length keeps every offset valid.
    for source in [
      "<!-- ---- names ---- -->",
      "<text>Smith & Wesson</text>",
      "<text>a &amp; b</text>",
      "<!-- banner -->\r\n<?xml version='1.0' encoding=\"windows-1251\"?>\r\n<root/>",
      "<!-- банер -->\n<?xml version=\"1.0\" кодування",
      "<root/>",
    ] {
      assert_eq!(XmlRepair::repair(source).len(), source.len(), "for {source}");
    }
  }

  #[test]
  fn blanks_dashes_inside_a_comment_body() {
    assert_eq!(XmlRepair::repair("<!-- -- -->"), "<!-- ~~ -->");
  }

  #[test]
  fn leaves_the_comment_terminator_intact() {
    // Blanking the closing dashes would leave the comment unterminated.
    assert!(XmlRepair::repair("<!------->").ends_with("-->"));
  }

  #[test]
  fn neutralizes_a_bare_ampersand() {
    assert_eq!(XmlRepair::repair("a & b"), "a ~ b");
  }

  #[test]
  fn leaves_a_real_entity_alone() {
    assert_eq!(XmlRepair::repair("a &amp; b"), "a &amp; b");
    assert_eq!(XmlRepair::repair("a &#38; b"), "a &#38; b");
  }

  #[test]
  fn treats_an_unterminated_entity_as_a_bare_ampersand() {
    assert_eq!(XmlRepair::repair("a &amp b"), "a ~amp b");
  }

  #[test]
  fn blanks_a_declaration_that_does_not_open_the_document() {
    assert_eq!(
      XmlRepair::repair("<!-- banner -->\n<?xml version=\"1.0\"?>\n<root/>"),
      "<!-- banner -->\n                     \n<root/>"
    );
  }

  #[test]
  fn leaves_an_opening_declaration_and_other_processing_instructions_alone() {
    for source in [
      "<?xml version=\"1.0\"?><root/>",
      "<root><?xml-stylesheet href=\"a\"?></root>",
    ] {
      assert_eq!(XmlRepair::repair(source), source);
    }
  }

  #[test]
  fn leaves_a_well_formed_document_untouched() {
    let source: &str = "<root><child id=\"a\">text</child></root>";

    assert_eq!(XmlRepair::repair(source), source);
  }
}

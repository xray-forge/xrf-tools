/// Escapes values spliced into XML text that a caller writes itself.
///
/// Only what XML requires is escaped: shipped files keep apostrophes, quotes and `>` raw, and escaping them would
/// change bytes an edit did not mean to touch.
pub struct XmlEscape;

impl XmlEscape {
  /// Escapes a raw value for use as character data.
  ///
  /// Escapes `&`, `<`, and the `>` of a `]]>`; any other `>` stays raw. An existing entity is escaped again.
  pub fn text(value: &str) -> String {
    let mut escaped: String = String::with_capacity(value.len());

    Self::push_text(&mut escaped, value);

    escaped
  }

  /// Appends [`Self::text`] of `value` to `out` in one pass, allocating only for `out`'s growth.
  pub fn push_text(out: &mut String, value: &str) {
    let mut written: usize = 0;

    for (at, byte) in value.bytes().enumerate() {
      let entity: &str = match byte {
        b'&' => "&amp;",
        b'<' => "&lt;",
        b'>' if value.as_bytes()[..at].ends_with(b"]]") => "&gt;",
        _ => continue,
      };

      out.push_str(&value[written..at]);
      out.push_str(entity);
      written = at + 1;
    }

    out.push_str(&value[written..]);
  }

  /// Escapes a raw value for use inside a double-quoted attribute.
  ///
  /// Escapes `"` as well as what character data needs, and writes tabs and line breaks as character references, since a
  /// parser reads literal ones as spaces. The apostrophe stays raw.
  pub fn attribute(value: &str) -> String {
    let mut escaped: String = String::with_capacity(value.len());

    Self::push_attribute(&mut escaped, value);

    escaped
  }

  /// Appends [`Self::attribute`] of `value` to `out` in one pass, allocating only for `out`'s growth.
  pub fn push_attribute(out: &mut String, value: &str) {
    let mut written: usize = 0;

    for (at, byte) in value.bytes().enumerate() {
      let entity: &str = match byte {
        b'&' => "&amp;",
        b'<' => "&lt;",
        b'>' if value.as_bytes()[..at].ends_with(b"]]") => "&gt;",
        b'"' => "&quot;",
        b'\t' => "&#9;",
        b'\n' => "&#10;",
        b'\r' => "&#13;",
        _ => continue,
      };

      out.push_str(&value[written..at]);
      out.push_str(entity);
      written = at + 1;
    }

    out.push_str(&value[written..]);
  }
}

#[cfg(test)]
mod tests {
  use crate::document::XmlDocument;
  use crate::write::XmlEscape;
  use crate::xml_parse_options::XmlParseOptions;

  #[test]
  fn text_escapes_only_what_character_data_requires() {
    assert_eq!(XmlEscape::text("a & b < c"), "a &amp; b &lt; c");
  }

  #[test]
  fn text_leaves_alone_what_shipped_data_writes_raw() {
    assert_eq!(XmlEscape::text("we'll go > there \"now\""), "we'll go > there \"now\"");
  }

  #[test]
  fn text_escapes_the_end_of_a_cdata_section() {
    let escaped: String = XmlEscape::text("a ]]> b ]] > c");

    assert_eq!(escaped, "a ]]&gt; b ]] > c");
    assert_eq!(
      XmlDocument::parse(&format!("<root>{escaped}</root>"), XmlParseOptions::default())
        .unwrap()
        .get_root()
        .get_text(),
      "a ]]> b ]] > c"
    );
  }

  #[test]
  fn attributes_also_escape_the_quote_they_are_wrapped_in() {
    assert_eq!(XmlEscape::attribute("a \" b & c"), "a &quot; b &amp; c");
  }

  #[test]
  fn attributes_leave_the_apostrophe_raw() {
    // Valid raw inside a double-quoted attribute.
    assert_eq!(XmlEscape::attribute("it's"), "it's");
  }

  #[test]
  fn attributes_keep_their_whitespace_through_a_parse() {
    let value: &str = "a\tb\nc\r\nd";
    let document: XmlDocument = XmlDocument::parse(
      &format!("<root value=\"{}\"/>", XmlEscape::attribute(value)),
      XmlParseOptions::default(),
    )
    .unwrap();

    assert_eq!(document.get_root().find_attribute("value"), Some(value));
  }

  #[test]
  fn escaping_an_already_escaped_value_escapes_its_ampersand_again() {
    assert_eq!(XmlEscape::text("&amp;"), "&amp;amp;");
  }
}

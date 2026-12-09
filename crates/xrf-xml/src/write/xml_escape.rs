/// Escaping for values spliced into XML written by hand.
///
/// Only what XML requires is escaped. Escaping more is valid but not harmless: shipped game data writes apostrophes,
/// quotes and `>` raw everywhere, so rewriting them as entities changes bytes an edit never meant to touch and diverges
/// from the file's own convention.
pub struct XmlEscape;

impl XmlEscape {
  /// Escape a value for use as XML character data.
  ///
  /// Escapes `&` and `<`, and the `>` of a `]]>`, the one sequence character data may not contain. Every other `>`
  /// stays raw. Pass a raw value: an existing entity is escaped again.
  pub fn text(value: &str) -> String {
    let mut escaped: String = String::with_capacity(value.len());

    Self::push_text(&mut escaped, value);

    escaped
  }

  /// [`Self::text`] written onto the end of `out`, in one pass and without allocating apart from `out`'s growth.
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

  /// Escape a value for use inside a double-quoted attribute.
  ///
  /// Adds the quote character to what character data needs, and writes tabs and line breaks as character references,
  /// since a parser reads a literal one in an attribute back as a space. The apostrophe is left raw because these
  /// writers quote attributes with `"`, so `'` carries no meaning inside one.
  pub fn attribute(value: &str) -> String {
    let mut escaped: String = String::with_capacity(value.len());

    Self::push_attribute(&mut escaped, value);

    escaped
  }

  /// [`Self::attribute`] written onto the end of `out`, in one pass and without allocating apart from `out`'s growth.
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
    // A dialogue line like "we'll jump that jackass" must come back out byte for byte.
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
    // Valid inside a double-quoted attribute, and one fewer entity in the output.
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

use memchr::memchr2;

use crate::document::{LtxItemKind, LtxKeyOperation, LtxParser, LtxSectionOperation};
use crate::syntax::{DEFAULT_KV_SEPARATOR, LTX_LINE_SEPARATOR, ROOT_SECTION, strip_engine_comment};

/// One line of a file being edited, as it is written, with the break ending it.
#[derive(Clone, Debug)]
pub(crate) struct LtxSourceLine {
  text: String,
  /// The name of the field the line holds; none for a header, an include, a comment or a blank line.
  key: Option<Box<str>>,
}

impl LtxSourceLine {
  pub(crate) fn new(text: impl Into<String>, key: Option<&str>) -> Self {
    Self {
      text: text.into(),
      key: key.map(Box::from),
    }
  }

  /// The header declaring `section`; none where it would not read back as that name alone.
  pub(crate) fn new_header(section: &str, line_break: &str) -> Option<Self> {
    let text: String = format!("[{section}]{line_break}");
    let is_read_back: bool = matches!(
      LtxParser::parse_line_in_section(&text),
      Ok(Some(LtxItemKind::Section { name, operation: LtxSectionOperation::Declare, parents, comment: None }))
        if name == section && parents.is_empty()
    );

    // No header declares the root section, though `[]` parses to its name.
    (is_read_back && section != ROOT_SECTION).then(|| Self::new(text, None))
  }

  /// The lines of `text`, each with its break: ended where the parser ends a statement, at a lone `\r` too, so a line
  /// holds one statement at most.
  pub(crate) fn split(text: &str) -> impl Iterator<Item = &str> {
    let mut rest: &str = text;

    std::iter::from_fn(move || {
      let end: usize = match memchr2(b'\n', b'\r', rest.as_bytes()) {
        Some(at) if rest[at..].starts_with(LTX_LINE_SEPARATOR) => at + LTX_LINE_SEPARATOR.len(),
        Some(at) => at + 1,
        None if rest.is_empty() => return None,
        None => rest.len(),
      };
      let (line, after): (&str, &str) = rest.split_at(end);

      rest = after;

      Some(line)
    })
  }

  pub(crate) fn get_text(&self) -> &str {
    &self.text
  }

  pub(crate) fn get_key(&self) -> Option<&str> {
    self.key.as_deref()
  }

  /// Whether the line is only a comment.
  pub(crate) fn is_comment(&self) -> bool {
    let text: &str = self.text.trim_start();

    text.starts_with(';') || text.starts_with("//")
  }

  pub(crate) fn is_blank(&self) -> bool {
    self.text.trim().is_empty()
  }

  /// Ends the line with `line_break` where the file ended on it without one.
  pub(crate) fn end_with(&mut self, line_break: &str) {
    if !self.text.ends_with(['\n', '\r']) {
      self.text.push_str(line_break);
    }
  }

  /// Sets the field `key` the line holds to `value`, what stands around it as it was. None, and the line left alone,
  /// where it would not read back so.
  pub(crate) fn set_field(&mut self, key: &str, value: &str) -> Option<()> {
    let text: String = self.write_value(value);

    Self::is_field(&text, key, value).then(|| self.text = text)
  }

  /// The line with `value` in place of the one it holds.
  fn write_value(&self, value: &str) -> String {
    let line: &str = &self.text;
    let field: &str = strip_engine_comment(line);
    let (before, held): (&str, &str) = match field.find('=') {
      Some(at) => field.split_at(at + 1),
      None => (field.trim_end(), &field[field.trim_end().len()..]),
    };
    let written: &str = held.trim();
    let gap: &str = match field.contains('=') {
      true if written.is_empty() => " ",
      true => &held[..held.len() - held.trim_start().len()],
      false => DEFAULT_KV_SEPARATOR,
    };
    let after: &str = if written.is_empty() {
      held.trim_start_matches([' ', '\t'])
    } else {
      &held[held.trim_end().len()..]
    };
    let comment: &str = &line[field.len()..];
    let space: &str = if after.is_empty() && !comment.trim().is_empty() {
      " "
    } else {
      ""
    };

    format!("{before}{gap}{value}{space}{after}{comment}")
  }

  /// A line of the field `key` set to `value`, to follow this one and laid out as it is where it holds a field:
  /// indented as far, and its `=` in the same column where this one's is padded out to it. None where it would not read
  /// back as that field.
  pub(crate) fn new_field_after(&self, key: &str, value: &str, line_break: &str) -> Option<Self> {
    let (indent, width): (&str, usize) = match self.key {
      Some(_) => self.measure_layout(),
      None => ("", 0),
    };
    let field: String = format!("{indent}{key:<width$}{DEFAULT_KV_SEPARATOR}{value}");
    let text: String = format!("{}{line_break}", field.trim_end());

    Self::is_field(&text, key, value).then(|| Self::new(text, Some(key)))
  }

  /// Whether `text` reads as the field `key` set to `value` and nothing else: the parser that reads the file judges
  /// what is written into it.
  fn is_field(text: &str, key: &str, value: &str) -> bool {
    matches!(
      LtxParser::parse_line_in_section(text),
      Ok(Some(LtxItemKind::Key { name, value: Some(held), operation: LtxKeyOperation::Set, .. }))
        if name == key && held == value
    )
  }

  /// What the field stands indented by, and the width its name is padded to; no width where it is not.
  fn measure_layout(&self) -> (&str, usize) {
    let indent: &str = &self.text[..self.text.len() - self.text.trim_start().len()];
    let field: &str = strip_engine_comment(&self.text);
    let name: &str = field.find('=').map_or("", |at| &field[indent.len()..at]);
    // Tabs stand for no fixed width, so a name padded by them lines up with nothing.
    let is_aligned: bool = name.ends_with("  ") && !name.contains('\t');

    (indent, if is_aligned { name.chars().count() - 1 } else { 0 })
  }
}

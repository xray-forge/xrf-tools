use memchr::memchr2;

use crate::document::{LtxItemKind, LtxKeyOperation, LtxParser, LtxSectionOperation};
use crate::syntax::{DEFAULT_KV_SEPARATOR, LTX_LINE_SEPARATOR, ROOT_SECTION, strip_engine_comment};

/// Line of an edited file as written, with its line break.
#[derive(Clone, Debug)]
pub(crate) struct LtxSourceLine {
  text: String,
  /// Name of the field on the line; `None` for a header, an include, a comment or a blank line.
  key: Option<Box<str>>,
}

impl LtxSourceLine {
  pub(crate) fn new(text: impl Into<String>, key: Option<&str>) -> Self {
    Self {
      text: text.into(),
      key: key.map(Box::from),
    }
  }

  /// Creates the header declaring `section`, or `None` when it would not read back as that name alone.
  pub(crate) fn new_header(section: &str, line_break: &str) -> Option<Self> {
    let text: String = format!("[{section}]{line_break}");
    let is_read_back: bool = matches!(
      LtxParser::parse_line_in_section(&text),
      Ok(Some(LtxItemKind::Section { name, operation: LtxSectionOperation::Declare, parents, comment: None }))
        if name == section && parents.is_empty()
    );

    // `[]` parses to the root section's name, but no header declares that section.
    (is_read_back && section != ROOT_SECTION).then(|| Self::new(text, None))
  }

  /// Splits `text` into lines with their breaks, at a lone `\r` too, as the parser ends a statement there.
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

  pub(crate) fn is_blank(&self) -> bool {
    self.text.trim().is_empty()
  }

  /// Adds `line_break` when the line has none.
  pub(crate) fn end_with(&mut self, line_break: &str) {
    if !self.text.ends_with(['\n', '\r']) {
      self.text.push_str(line_break);
    }
  }

  /// Sets the line's field `key` to `value`, keeping the text around it. Returns `None`, and changes nothing, when it
  /// would not read back.
  pub(crate) fn set_field(&mut self, key: &str, value: &str) -> Option<()> {
    let text: String = self.write_value(value);

    Self::is_field(&text, key, value).then(|| self.text = text)
  }

  /// Returns the line with its value replaced by `value`.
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

  /// Creates a line setting `key` to `value`, with this line's indentation and `=` alignment when it holds a field.
  /// Returns `None` when it would not read back as that field.
  pub(crate) fn new_field_after(&self, key: &str, value: &str, line_break: &str) -> Option<Self> {
    let (indent, width): (&str, usize) = match self.key {
      Some(_) => self.measure_layout(),
      None => ("", 0),
    };
    let field: String = format!("{indent}{key:<width$}{DEFAULT_KV_SEPARATOR}{value}");
    let text: String = format!("{}{line_break}", field.trim_end());

    Self::is_field(&text, key, value).then(|| Self::new(text, Some(key)))
  }

  /// Returns whether the parser reads `text` as the field `key` set to `value` and nothing else.
  fn is_field(text: &str, key: &str, value: &str) -> bool {
    matches!(
      LtxParser::parse_line_in_section(text),
      Ok(Some(LtxItemKind::Key { name, value: Some(held), operation: LtxKeyOperation::Set, .. }))
        if name == key && held == value
    )
  }

  /// Returns the field's indentation and the width its name is padded to, or 0 when it is not padded.
  fn measure_layout(&self) -> (&str, usize) {
    let indent: &str = &self.text[..self.text.len() - self.text.trim_start().len()];
    let field: &str = strip_engine_comment(&self.text);
    let name: &str = field.find('=').map_or("", |at| &field[indent.len()..at]);
    // Tabs have no fixed width, so a name padded by them is not aligned.
    let is_aligned: bool = name.ends_with("  ") && !name.contains('\t');

    (indent, if is_aligned { name.chars().count() - 1 } else { 0 })
  }
}

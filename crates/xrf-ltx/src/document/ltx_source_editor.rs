use xrf_error::{XrfError, XrfResult};

use crate::document::{LtxDocument, LtxItem, LtxItemKind, LtxParser, LtxSectionOperation};
use crate::syntax::{
  DEFAULT_KV_SEPARATOR, LTX_LINE_SEPARATOR, find_value_change, fold_section_name, new_value_change_error,
  strip_engine_comment,
};

/// Changes the text of one LTX file a field at a time, leaving every line it is not asked to change as it was written:
/// comments, order, alignment and line breaks with it.
///
/// It edits the sections the file declares itself, and knows nothing of what they inherit or of the files around it.
#[derive(Clone, Debug)]
pub struct LtxSourceEditor {
  /// The file's lines, each with the break ending it.
  lines: Vec<String>,
  /// The break a line added to the file ends with.
  line_break: &'static str,
}

impl LtxSourceEditor {
  /// Starts from `text`, the whole of a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not parse, so nothing is written into one that is broken already.
  pub fn new(text: &str) -> XrfResult<Self> {
    let editor: Self = Self {
      lines: text.split_inclusive('\n').map(String::from).collect(),
      line_break: if text.contains('\n') && !text.contains(LTX_LINE_SEPARATOR) {
        "\n"
      } else {
        LTX_LINE_SEPARATOR
      },
    };

    editor.parse()?;

    Ok(editor)
  }

  /// The file as it stands.
  pub fn get_text(&self) -> String {
    self.lines.concat()
  }

  /// Whether the file declares `section` itself.
  ///
  /// # Errors
  ///
  /// Returns an error when the file no longer parses.
  pub fn has_section(&self, section: &str) -> XrfResult<bool> {
    Ok(Self::find_body(&self.parse()?, section).is_some())
  }

  /// Writes `value` as the field `key` of `section`: in its line where the section has one, else in a line of its own
  /// after the section's last field.
  ///
  /// # Errors
  ///
  /// Returns an error when the file declares no such section, or `value` would not read back as it is.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    if let Some(change) = find_value_change(value, true) {
      return Err(new_value_change_error(section, key, change));
    }

    let document: LtxDocument = self.parse()?;
    let body: &[LtxItem] = Self::require_body(&document, section)?;

    // The last of a key's lines is the one read.
    if let Some(field) = body[1..].iter().rev().find(|item| Self::is_field(item, key)) {
      let line: &mut String = &mut self.lines[field.span.get_line() - 1];

      *line = Self::rewrite_value(line, value);

      return Ok(());
    }

    let last: &LtxItem = body
      .iter()
      .rev()
      .find(|item| matches!(item.kind, LtxItemKind::Key { .. }))
      .unwrap_or(&body[0]);
    let at: usize = last.span.get_line();
    let line: String = match &last.kind {
      LtxItemKind::Key { .. } => Self::write_like(&self.lines[at - 1], key, value),
      _ => format!("{key}{DEFAULT_KV_SEPARATOR}{value}"),
    };

    self.end_line(at - 1);
    self.lines.insert(at, format!("{}{}", line.trim_end(), self.line_break));

    Ok(())
  }

  /// Declares `section` holding `fields` at the end of the file, or makes those its only fields where the file declares
  /// it already: what they say is written into the lines there, and the lines of any other field go.
  ///
  /// # Errors
  ///
  /// As [`Self::set`].
  pub fn set_section(&mut self, section: &str, fields: &[(String, String)]) -> XrfResult {
    let document: LtxDocument = self.parse()?;

    match Self::find_body(&document, section) {
      Some(body) => {
        // From the end, so a line taken out moves none still to be.
        for item in body.iter().rev() {
          if let LtxItemKind::Key { name, .. } = &item.kind
            && !fields.iter().any(|(key, _)| **key == **name)
          {
            self.lines.remove(item.span.get_line() - 1);
          }
        }
      }
      None => {
        if let Some(last) = self.lines.len().checked_sub(1) {
          self.end_line(last);

          if !self.lines[last].trim().is_empty() {
            self.lines.push(String::from(self.line_break));
          }
        }

        self.lines.push(format!("[{section}]{}", self.line_break));
      }
    }

    fields.iter().try_for_each(|(key, value)| self.set(section, key, value))
  }

  fn parse(&self) -> XrfResult<LtxDocument> {
    LtxParser::new(self.get_text().chars()).parse_document()
  }

  /// The header of `section` and the statements under it, or `None` where the file declares no such section.
  fn find_body<'d>(document: &'d LtxDocument, section: &str) -> Option<&'d [LtxItem]> {
    let items: &[LtxItem] = document.get_items();
    let is_header = |item: &LtxItem| matches!(item.kind, LtxItemKind::Section { .. });
    let start: usize = items.iter().position(|item| match &item.kind {
      LtxItemKind::Section { name, operation, .. } => {
        *operation == LtxSectionOperation::Declare && fold_section_name(name) == fold_section_name(section)
      }
      _ => false,
    })?;
    let length: usize = items[start + 1..]
      .iter()
      .position(is_header)
      .map_or(items.len() - start, |length| length + 1);

    Some(&items[start..start + length])
  }

  fn require_body<'d>(document: &'d LtxDocument, section: &str) -> XrfResult<&'d [LtxItem]> {
    Self::find_body(document, section)
      .ok_or_else(|| XrfError::not_found(format!("The file declares no section [{section}]")))
  }

  fn is_field(item: &LtxItem, key: &str) -> bool {
    matches!(&item.kind, LtxItemKind::Key { name, .. } if **name == *key)
  }

  /// `line` with `value` in place of the one it holds, what stands around it as it was.
  fn rewrite_value(line: &str, value: &str) -> String {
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

  /// A line of `key` and `value` laid out as `line`, the one above it, is: indented as far, and its `=` in the same
  /// column where that one's is padded out to it.
  fn write_like(line: &str, key: &str, value: &str) -> String {
    let indent: &str = &line[..line.len() - line.trim_start().len()];
    let field: &str = strip_engine_comment(line);
    let name: &str = field.find('=').map_or("", |at| &field[indent.len()..at]);
    // Tabs stand for no fixed width, so a name padded by them lines up with nothing.
    let is_aligned: bool = name.ends_with("  ") && !name.contains('\t');
    let width: usize = if is_aligned { name.chars().count() - 1 } else { 0 };

    format!("{indent}{key:<width$}{DEFAULT_KV_SEPARATOR}{value}")
  }

  /// Ends the line at `index` with a break where the file ended on it without one.
  fn end_line(&mut self, index: usize) {
    if !self.lines[index].ends_with('\n') {
      self.lines[index].push_str(self.line_break);
    }
  }
}

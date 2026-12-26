use crate::editing::LtxSourceLine;

/// The lines of a file from one header to the next, or those before the first header.
#[derive(Clone, Debug, Default)]
pub(crate) struct LtxSourceSection {
  /// The header first, for all but the lines before the first one.
  lines: Vec<LtxSourceLine>,
  /// Whether the header names parents.
  is_inheriting: bool,
}

impl LtxSourceSection {
  pub(crate) fn new(header: LtxSourceLine, is_inheriting: bool) -> Self {
    Self {
      lines: vec![header],
      is_inheriting,
    }
  }

  pub(crate) fn is_inheriting(&self) -> bool {
    self.is_inheriting
  }

  pub(crate) fn get_lines(&self) -> &[LtxSourceLine] {
    &self.lines
  }

  pub(crate) fn get_last_line_mut(&mut self) -> Option<&mut LtxSourceLine> {
    self.lines.last_mut()
  }

  pub(crate) fn push(&mut self, line: LtxSourceLine) {
    self.lines.push(line);
  }

  /// Writes `value` as the field `key`: in its line where the section has one, else in a line of its own after the last
  /// field, or after the header where there is none. None, and nothing changed, where it would not read back so.
  pub(crate) fn set(&mut self, key: &str, value: &str, line_break: &str) -> Option<()> {
    // The last of a key's lines is the one read.
    if let Some(line) = self.lines.iter_mut().rev().find(|line| line.get_key() == Some(key)) {
      return line.set_field(key, value);
    }

    let last: usize = self
      .lines
      .iter()
      .rposition(|line| line.get_key().is_some())
      .unwrap_or_default();
    let line: LtxSourceLine = self.lines[last].new_field_after(key, value, line_break)?;

    self.lines[last].end_with(line_break);
    self.lines.insert(last + 1, line);

    Some(())
  }

  /// Takes out the line of every field `is_kept` does not name.
  pub(crate) fn retain_fields(&mut self, is_kept: impl Fn(&str) -> bool) {
    self.lines.retain(|line| line.get_key().is_none_or(&is_kept));
  }
}

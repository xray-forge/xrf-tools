use crate::editing::LtxSourceLine;

/// Lines of a file from one header to the next, or those before the first header.
#[derive(Clone, Debug, Default)]
pub(crate) struct LtxSourceSection {
  /// Lines in order, the header first where there is one.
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

  /// Sets the field `key` in its line, or in a new one after the last field, or after the header when there is none.
  /// Returns `None`, and changes nothing, when it would not read back.
  pub(crate) fn set(&mut self, key: &str, value: &str, line_break: &str) -> Option<()> {
    // The last line of a repeated key is the one read.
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

  /// Removes the line of every field whose name `is_kept` rejects.
  pub(crate) fn retain_fields(&mut self, is_kept: impl Fn(&str) -> bool) {
    self.lines.retain(|line| line.get_key().is_none_or(&is_kept));
  }
}

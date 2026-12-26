use crate::editing::LtxSourceLine;

/// The lines of a file from one header to the next, or those before the first header.
#[derive(Clone, Debug, Default)]
pub(crate) struct LtxSourceSection {
  /// Declared name; `None` for the lines before the first header and for a patch.
  name: Option<Box<str>>,
  /// The header first, for all but the lines before the first one.
  lines: Vec<LtxSourceLine>,
  /// Whether the header names parents.
  is_inheriting: bool,
}

impl LtxSourceSection {
  pub(crate) fn new(name: Option<&str>, header: LtxSourceLine, is_inheriting: bool) -> Self {
    Self {
      name: name.map(Box::from),
      lines: vec![header],
      is_inheriting,
    }
  }

  pub(crate) fn get_name(&self) -> Option<&str> {
    self.name.as_deref()
  }

  /// Returns the names of its fields, in order.
  pub(crate) fn list_fields(&self) -> impl Iterator<Item = &str> {
    self.lines.iter().filter_map(LtxSourceLine::get_key)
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

  /// Removes and returns the comments at the end that follow a blank line: they describe the next header.
  pub(crate) fn take_next_comments(&mut self) -> Vec<LtxSourceLine> {
    let count: usize = self.lines.iter().rev().take_while(|line| line.is_comment()).count();
    let at: usize = self.lines.len() - count;

    if at > 0 && self.lines[at - 1].is_blank() {
      self.lines.split_off(at)
    } else {
      Vec::new()
    }
  }

  /// Appends the lines of `section` without its header, and without doubling a blank line.
  pub(crate) fn absorb(&mut self, section: Self) {
    let is_blank: bool = self.lines.last().is_none_or(LtxSourceLine::is_blank);

    self.lines.extend(
      section
        .lines
        .into_iter()
        .skip(1)
        .skip_while(|line| is_blank && line.is_blank()),
    );
  }

  /// Removes the blank lines at the end.
  pub(crate) fn trim_end(&mut self) {
    while self.lines.last().is_some_and(LtxSourceLine::is_blank) {
      self.lines.pop();
    }
  }

  /// Takes out the line of every field `is_kept` does not name.
  pub(crate) fn retain_fields(&mut self, is_kept: impl Fn(&str) -> bool) {
    self.lines.retain(|line| line.get_key().is_none_or(&is_kept));
  }
}

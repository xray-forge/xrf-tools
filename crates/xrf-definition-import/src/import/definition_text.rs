use std::fmt::{Display, Write};

use xrf_error::XrfResult;
use xrf_ltx::Ltx;

/// A definition file being written, a header and its fields at a time.
#[derive(Clone, Debug, Default)]
pub(crate) struct DefinitionText {
  text: String,
  definitions: usize,
}

impl DefinitionText {
  /// Returns the name `section`'s definition takes: a dot would part it in two, so it is written as an underscore.
  pub(crate) fn get_name(section: &str) -> String {
    section.replace('.', "_")
  }

  /// Starts the definition `path` heads, such as `effect.bread`.
  pub(crate) fn push_header(&mut self, path: &str) {
    self.definitions += 1;
    self.push_part(path);
  }

  /// Starts the part `path` heads of a definition started before, such as `item.bread.usage`, a blank line after the
  /// last.
  pub(crate) fn push_part(&mut self, path: &str) {
    if !self.text.is_empty() {
      self.text.push('\n');
    }

    self.push_line(format_args!("[{path}]"));
  }

  pub(crate) fn push_field(&mut self, path: &str, value: impl Display) {
    self.push_line(format_args!("{path} = {value}"));
  }

  pub(crate) fn count_definitions(&self) -> usize {
    self.definitions
  }

  /// Returns the text as the LTX formatter writes it.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back as it is.
  pub(crate) fn into_text(self) -> XrfResult<String> {
    Ltx::format_from_str(&self.text)
  }

  fn push_line(&mut self, line: impl Display) {
    // Writing to a `String` never fails.
    let _ = writeln!(self.text, "{line}");
  }
}

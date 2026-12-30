use std::fmt::Write;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

/// Configs a formatting run could not read or parse, so that its error names all of them at once.
#[derive(Debug, Default)]
pub(crate) struct LtxFormatFailures {
  /// One line for each config: its path and the reason.
  lines: Vec<String>,
}

impl LtxFormatFailures {
  /// Returns the value of `result`, or records its error under `path` and returns `None`.
  pub(crate) fn take<T>(&mut self, path: &Path, result: XrfResult<T>) -> Option<T> {
    result
      .map_err(|error| self.lines.push(format!("{}: {error}", format_path(path))))
      .ok()
  }

  /// Fails when any config was recorded.
  ///
  /// # Errors
  ///
  /// Returns an error that names every recorded config with its reason.
  pub(crate) fn ensure_none(&self) -> XrfResult {
    if self.lines.is_empty() {
      return Ok(());
    }

    let mut message: String = format!("{} file(s) cannot be read as LTX:", self.lines.len());

    for line in &self.lines {
      let _ = write!(message, "\n  {line}");
    }

    Err(XrfError::invalid(message))
  }
}

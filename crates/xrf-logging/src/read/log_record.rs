use std::fmt;

use log::Level;

use crate::line::log_layout::LogLayout;
use crate::read::log_record_head::LogRecordHead;

/// Record read back from a log file: its lines, file span and parts. `Display` writes it as logged, with a count of
/// lines past [`Self::MOST_LINES`].
#[derive(Clone, Debug)]
pub struct LogRecord {
  start: u64,
  end: u64,
  timestamp: String,
  level: Level,
  target: String,
  /// Message with continuation lines unindented.
  text: String,
  /// Record lines as written.
  written: String,
  lines: usize,
  /// Number of lines cut past `MOST_LINES`.
  cut: usize,
}

impl LogRecord {
  /// Maximum lines kept per record; backtraces fit, large dumps are cut.
  pub const MOST_LINES: usize = 400;

  /// Creates the record `head` starts, its first line spanning `start` to `end`.
  pub(crate) fn new(head: &LogRecordHead<'_>, start: u64, end: u64, line: &str) -> Self {
    Self {
      start,
      end,
      timestamp: head.timestamp.to_owned(),
      level: head.level,
      target: head.target.to_owned(),
      text: head.text.to_owned(),
      written: line.to_owned(),
      lines: 1,
      cut: 0,
    }
  }

  /// Adds a continuation `line` ending at `end`.
  pub(crate) fn push_line(&mut self, line: &str, end: u64) {
    self.end = end;

    if self.lines >= Self::MOST_LINES {
      self.cut += 1;

      return;
    }

    self.text.push('\n');
    self.text.push_str(line.strip_prefix(LogLayout::INDENT).unwrap_or(line));
    self.written.push('\n');
    self.written.push_str(line);
    self.lines += 1;
  }

  /// Returns the byte offset of the first line.
  pub fn get_start(&self) -> u64 {
    self.start
  }

  /// Returns the byte offset after the last line.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// Returns the logged timestamp.
  pub fn get_timestamp(&self) -> &str {
    &self.timestamp
  }

  /// Returns the level.
  pub fn get_level(&self) -> Level {
    self.level
  }

  /// Returns the target, the logging module path unless named.
  pub fn get_target(&self) -> &str {
    &self.target
  }

  /// Returns the full message, continuation lines unindented.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// Returns the number of shown lines, including the cut note.
  pub fn count_lines(&self) -> usize {
    self.lines + usize::from(self.cut > 0)
  }
}

impl fmt::Display for LogRecord {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(&self.written)?;

    if self.cut > 0 {
      write!(formatter, "\n{}[{} more lines left out]", LogLayout::INDENT, self.cut)?;
    }

    Ok(())
  }
}

use std::fmt;

use log::Level;

use crate::line::log_layout::LogLayout;
use crate::read::log_record_head::LogRecordHead;

/// One record read back from a log file: its first line and every further line, where it lies in the file, and its
/// parts. Shown (`Display`), it reads as it was written, a record whose further lines ran past
/// [`Self::MOST_LINES`] ending in how many were left out.
#[derive(Clone, Debug)]
pub struct LogRecord {
  start: u64,
  end: u64,
  timestamp: String,
  level: Level,
  target: String,
  /// The message, its further lines without their indent.
  text: String,
  /// The record's lines as written.
  written: String,
  lines: usize,
  /// The further lines past `MOST_LINES`, left out.
  cut: usize,
}

impl LogRecord {
  /// How many lines a record keeps: a backtrace's few hundred fit, a dump of thousands is cut.
  pub const MOST_LINES: usize = 400;

  /// The record `head` begins, its first line `line` lying from `start` to `end` in the file.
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

  /// Adds `line`, a further line of the record ending at `end` in the file.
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

  /// Where its first line starts in the file.
  pub fn get_start(&self) -> u64 {
    self.start
  }

  /// Where the line after its last starts in the file.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// When it was logged, as its line stamps it.
  pub fn get_timestamp(&self) -> &str {
    &self.timestamp
  }

  /// The level it was logged at.
  pub fn get_level(&self) -> Level {
    self.level
  }

  /// Its target, the module path that logged it unless named.
  pub fn get_target(&self) -> &str {
    &self.target
  }

  /// Its message, every line of it, without the indent its further lines are written with.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  /// How many lines it shows, the note of lines left out included.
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

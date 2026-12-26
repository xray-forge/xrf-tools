use std::fmt::Write;

use log::Record;

use crate::line::log_timestamp::LogTimestamp;

/// Line layout of every log, read back by [`crate::LogRecords`]: env_logger's default format with millisecond stamps.
pub struct LogLayout;

impl LogLayout {
  /// Prefix of each continuation line.
  const CONTINUATION: &'static str = "\n    ";

  /// Bytes most lines fit in.
  const USUAL_LENGTH: usize = 256;

  /// Indent of continuation lines, which tells them apart from the next record's first line.
  pub(crate) const INDENT: &'static str = "    ";

  /// Formats `record` at `timestamp`: `[<time> <level> <target>] <text>`, the level padded to five and continuation
  /// lines indented.
  pub fn format_line(record: &Record<'_>, timestamp: &LogTimestamp) -> String {
    let mut line: String = String::with_capacity(Self::USUAL_LENGTH);

    // Fails only when the message's own formatting does, which ends the text there.
    let _ = write!(line, "[{timestamp} {:<5} {}] ", record.level(), record.target());
    let text: usize = line.len();
    let _ = write!(line, "{}", record.args());

    if let Some(ended) = line[text..].find('\n') {
      let further: String = line.split_off(text + ended);

      line.push_str(&further.replace('\n', Self::CONTINUATION));
    }

    line.push('\n');
    line
  }
}

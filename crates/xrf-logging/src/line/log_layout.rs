use log::Record;

use crate::line::log_timestamp::LogTimestamp;

/// Line layout of every log, the process's and its companions', which [`crate::LogRecords`] reads back: env_logger's
/// default format, stamped to the millisecond so bursts stay ordered.
pub struct LogLayout;

impl LogLayout {
  /// Prefix of each continuation line.
  const CONTINUATION: &'static str = "\n    ";

  /// Indent of continuation lines, which tells them apart from the next record's first line.
  pub(crate) const INDENT: &'static str = "    ";

  /// Formats `record` at `timestamp`: `[<time> <level> <target>] <text>`, the level padded to five and continuation
  /// lines indented.
  pub fn format_line(record: &Record<'_>, timestamp: &LogTimestamp) -> String {
    let text: String = record.args().to_string();
    let mut line: String = format!("[{timestamp} {:<5} {}] ", record.level(), record.target());

    line.push_str(&text.replace('\n', Self::CONTINUATION));
    line.push('\n');
    line
  }
}

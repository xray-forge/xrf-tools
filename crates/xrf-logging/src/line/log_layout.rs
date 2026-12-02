use env_logger::Builder;
use log::Record;

use crate::line::log_timestamp::LogTimestamp;

/// Line layout shared by the backend and UI logs: env_logger's default format with millisecond stamps.
pub struct LogLayout;

impl LogLayout {
  /// Prefix of each continuation line, as env_logger indents them.
  const CONTINUATION: &'static str = "\n    ";

  /// Indent of continuation lines, which tells them apart from the next record's first line.
  pub(crate) const INDENT: &'static str = "    ";

  /// Configures `logger` with env_logger's default format and millisecond stamps, so bursts stay ordered.
  pub fn configure(logger: &mut Builder) {
    logger.default_format().format_timestamp_millis();
  }

  /// Formats `record` at `timestamp` as [`Self::configure`] does for a file: `[<time> <level> <target>] <text>`, with
  /// continuation lines indented and no styles.
  pub fn format_line(record: &Record<'_>, timestamp: &LogTimestamp) -> String {
    let text: String = record.args().to_string();
    let mut line: String = format!("[{timestamp} {:<5} {}] ", record.level(), record.target());

    line.push_str(&text.replace('\n', Self::CONTINUATION));
    line.push('\n');
    line
  }
}

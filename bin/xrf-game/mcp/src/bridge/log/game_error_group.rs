use log::Level;
use xrf_logging::LogRecord;

/// Counted records of one level, target and message, with first and last stamps.
pub(crate) struct GameErrorGroup {
  /// Record level.
  pub(crate) level: Level,
  /// Logging target.
  pub(crate) target: String,
  /// Message, cut to [`Self::LONGEST_TEXT`] characters.
  pub(crate) text: String,
  /// Record count.
  pub(crate) count: usize,
  /// First record's stamp.
  pub(crate) first: String,
  /// Last record's stamp.
  pub(crate) last: String,
}

impl GameErrorGroup {
  /// Maximum message characters shown; the log keeps it whole.
  pub(crate) const LONGEST_TEXT: usize = 2_000;

  /// Creates the group started by `record`.
  pub(crate) fn of(record: &LogRecord) -> Self {
    let text: &str = record.get_text();
    let shown: String = match text.char_indices().nth(Self::LONGEST_TEXT) {
      Some((end, _)) => format!("{} [cut; the log holds it whole]", &text[..end]),
      None => text.to_owned(),
    };

    Self {
      level: record.get_level(),
      target: record.get_target().to_owned(),
      text: shown,
      count: 1,
      first: record.get_timestamp().to_owned(),
      last: record.get_timestamp().to_owned(),
    }
  }

  /// Counts `record` as the group's latest.
  pub(crate) fn count(&mut self, record: &LogRecord) {
    self.count += 1;
    self.last = record.get_timestamp().to_owned();
  }

  /// Formats the group for `game_errors`: a line with level, target, count and stamps, then the indented message.
  pub(crate) fn describe(&self) -> String {
    let times: String = match self.count {
      1 => format!("once at {}", self.first),
      count => format!("{count} times from {} to {}", self.first, self.last),
    };

    format!(
      "{} {}, {times}:\n    {}",
      self.level,
      self.target,
      self.text.replace('\n', "\n    ")
    )
  }
}

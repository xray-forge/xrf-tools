use log::Level;
use xrf_logging::LogRecord;

/// Records of one level, target and message, counted, with the stamps of the first and the last.
pub(crate) struct GameErrorGroup {
  /// The records' level.
  pub(crate) level: Level,
  /// What logged them.
  pub(crate) target: String,
  /// The message, cut to [`Self::LONGEST_TEXT`] characters.
  pub(crate) text: String,
  /// How many records it holds.
  pub(crate) count: usize,
  /// The first record's stamp.
  pub(crate) first: String,
  /// The last record's stamp.
  pub(crate) last: String,
}

impl GameErrorGroup {
  /// How much of a message a group shows: a few lines; the log holds it whole.
  pub(crate) const LONGEST_TEXT: usize = 2_000;

  /// The group `record` starts.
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

  /// Counts `record`, one of the group's, as its last.
  pub(crate) fn count(&mut self, record: &LogRecord) {
    self.count += 1;
    self.last = record.get_timestamp().to_owned();
  }

  /// The group as `game_errors` shows it: a line naming the level, the target, the count and the stamps, then the
  /// message, each of its lines indented.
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

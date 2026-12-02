use std::str::FromStr;

use log::LevelFilter;
use serde_json::Value;
use xrf_logging::LogRecord;

use crate::bridge::log::game_log_mark::GameLogMark;

/// `game_log` query: the newest records within a line budget, at a minimum level, containing a text in message or
/// target, optionally after a mark. Bounds are checked before reading.
#[derive(Clone, Debug)]
pub(crate) struct GameLogQuery {
  /// Line budget; the newest record is always returned whole.
  pub(crate) lines: usize,
  /// Minimum level.
  pub(crate) level: LevelFilter,
  /// Lowercased text to match, ignoring case.
  pub(crate) text: Option<String>,
  /// Where an earlier read stopped; `None` reads the tail.
  pub(crate) after: Option<GameLogMark>,
}

impl GameLogQuery {
  /// Default line budget.
  pub(crate) const LINES: usize = 100;

  /// Maximum line budget, a few backtraces or about 300 KB.
  pub(crate) const MOST_LINES: usize = 2_000;

  /// Maximum match text length: a phrase, not a document.
  pub(crate) const LONGEST_MATCH: usize = 200;

  /// Parses `game_log` `arguments`: optional `lines`, `level`, `match` and `after`.
  ///
  /// # Errors
  ///
  /// Returns which argument is invalid: `lines` outside 1 to [`Self::MOST_LINES`], an unknown `level`, a non-text or
  /// overlong `match`, or a non-mark `after`.
  pub(crate) fn of(arguments: &Value) -> Result<Self, String> {
    let lines: usize = match arguments.get("lines") {
      None | Some(Value::Null) => Self::LINES,
      Some(lines) => lines
        .as_u64()
        .and_then(|lines| usize::try_from(lines).ok())
        .filter(|lines| (1..=Self::MOST_LINES).contains(lines))
        .ok_or_else(|| format!("'lines' must be a whole number from 1 to {}", Self::MOST_LINES))?,
    };
    let level: LevelFilter = match Self::read_text(arguments, "level")? {
      None => LevelFilter::Trace,
      Some(level) => LevelFilter::from_str(level)
        .ok()
        .filter(|level| *level != LevelFilter::Off)
        .ok_or("'level' must be error, warn, info, debug or trace")?,
    };
    let text: Option<String> = match Self::read_text(arguments, "match")? {
      Some(text) if text.chars().count() > Self::LONGEST_MATCH => {
        return Err(format!("'match' is longer than {} characters", Self::LONGEST_MATCH));
      }
      text => text.filter(|text| !text.is_empty()).map(str::to_lowercase),
    };

    Ok(Self {
      lines,
      level,
      text,
      after: Self::read_mark(arguments)?,
    })
  }

  /// Reads the `after` mark from `arguments`, if given.
  ///
  /// # Errors
  ///
  /// Returns an error when `after` is not text or not a mark (`GameLogMark::parse`).
  pub(crate) fn read_mark(arguments: &Value) -> Result<Option<GameLogMark>, String> {
    Self::read_text(arguments, "after")?.map(GameLogMark::parse).transpose()
  }

  /// Returns whether `record` matches: at or above the level, with the text in its message or target.
  pub(crate) fn keeps(&self, record: &LogRecord) -> bool {
    record.get_level() <= self.level
      && self.text.as_deref().is_none_or(|text| {
        record.get_target().to_lowercase().contains(text) || record.get_text().to_lowercase().contains(text)
      })
  }

  /// Reads text argument `name`, if given.
  ///
  /// # Errors
  ///
  /// Returns an error when it is given but not text.
  fn read_text<'a>(arguments: &'a Value, name: &str) -> Result<Option<&'a str>, String> {
    match arguments.get(name) {
      None | Some(Value::Null) => Ok(None),
      Some(value) => value
        .as_str()
        .map(Some)
        .ok_or_else(|| format!("'{name}' must be a string")),
    }
  }
}

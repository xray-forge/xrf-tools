use std::str::FromStr;

use log::LevelFilter;
use serde_json::Value;
use xrf_logging::LogRecord;

use crate::bridge::log::game_log_mark::GameLogMark;

/// What `game_log` asks of the game's log: the newest records within a count of lines, at a least level, whose message
/// or target holds a text, and only those logged after a mark. Every bound refuses before the log is read.
#[derive(Clone, Debug)]
pub(crate) struct GameLogQuery {
  /// How many lines the records answered may take; the newest record is answered whole however many it takes.
  pub(crate) lines: usize,
  /// The least level answered.
  pub(crate) level: LevelFilter,
  /// The text a record holds, lowercased, matched without regard to case.
  pub(crate) text: Option<String>,
  /// Where an earlier read stopped, none to read the log's tail.
  pub(crate) after: Option<GameLogMark>,
}

impl GameLogQuery {
  /// The lines answered unless asked otherwise.
  pub(crate) const LINES: usize = 100;

  /// The most lines answered, an ask past it refused: a few backtraces' worth, about 300 KB.
  pub(crate) const MOST_LINES: usize = 2_000;

  /// How long the text matched may be: a phrase of a message, not a document.
  pub(crate) const LONGEST_MATCH: usize = 200;

  /// The query `game_log`'s `arguments` ask: `lines`, `level`, `match` and `after`, each optional.
  ///
  /// # Errors
  ///
  /// Returns which argument does not read: `lines` no whole number from 1 to [`Self::MOST_LINES`], `level` no level,
  /// `match` no text or past [`Self::LONGEST_MATCH`], `after` no mark.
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

  /// The mark `arguments` give as `after`, none where they give none.
  ///
  /// # Errors
  ///
  /// Returns that `after` is no text, or no mark (`GameLogMark::parse`).
  pub(crate) fn read_mark(arguments: &Value) -> Result<Option<GameLogMark>, String> {
    Self::read_text(arguments, "after")?.map(GameLogMark::parse).transpose()
  }

  /// Whether `record` is answered: at the level or above, and holding the text in its message or its target.
  pub(crate) fn keeps(&self, record: &LogRecord) -> bool {
    record.get_level() <= self.level
      && self.text.as_deref().is_none_or(|text| {
        record.get_target().to_lowercase().contains(text) || record.get_text().to_lowercase().contains(text)
      })
  }

  /// The text argument `name`, none where it is not given.
  ///
  /// # Errors
  ///
  /// Returns that it is given and is no text.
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

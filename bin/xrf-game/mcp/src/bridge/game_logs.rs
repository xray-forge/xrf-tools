use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use log::Level;
use xrf_directories::DataDirectories;
use xrf_error::{XrfError, XrfResult};
use xrf_logging::{LogPanic, LogRecord, LogRecords};

use crate::bridge::game_errors::GameErrors;
use crate::bridge::game_log_file::GameLogFile;
use crate::bridge::game_log_mark::GameLogMark;
use crate::bridge::game_log_query::GameLogQuery;
use crate::bridge::game_log_tail::GameLogTail;

/// The game's log files as the bridge reads them from disk, so a game that hung or crashed still has its log read. A
/// log is read as its records (`LogRecords`), one at a time, whatever its size.
pub struct GameLogs {
  directories: Vec<PathBuf>,
}

impl GameLogs {
  /// The game's local data identifier, which names the folder its logs fall back to.
  const IDENTIFIER: &'static str = "com.xrf.game";

  /// What every game log's name starts with; the bridge's own never does.
  const PREFIX: &'static str = "xrf-game.";

  /// How far from its end a tail first reads a log, widened fourfold until it holds enough: a few thousand records,
  /// most tails' worth, read in a few milliseconds.
  const FIRST_WINDOW: u64 = 256 * 1024;

  /// The lines of error records a dead game's answer carries beside its panics.
  const LAST_ERROR_LINES: usize = 40;

  /// The game's log directories, found as the game finds them: beside the executable both sit beside, else its local
  /// data directory.
  pub fn locate() -> Self {
    Self {
      directories: DataDirectories::for_identifier(Self::IDENTIFIER).get_logs_directories(),
    }
  }

  /// Logs in `directories` alone, as a test names them.
  pub fn new(directories: Vec<PathBuf>) -> Self {
    Self { directories }
  }

  /// The newest game log's records `query` asks for, with its path and the mark to read on from.
  ///
  /// Without a mark it reads back from the log's end, widening its window until it holds the lines asked for or reaches
  /// the top; with one, from the mark.
  ///
  /// # Errors
  ///
  /// Returns why no log can be read: the game never wrote one, or it cannot be read.
  pub(crate) fn read(&self, query: &GameLogQuery) -> XrfResult<String> {
    let file: GameLogFile = self.open_newest()?;
    let mut notes: Vec<String> = Vec::new();
    let (tail, end, is_whole) = match &query.after {
      Some(after) => {
        let (start, note) = file.resolve(after);
        let (tail, end) = Self::collect(&file, start, query)?;

        notes.extend(note);
        (tail, end, true)
      }
      None => {
        let mut window: u64 = Self::FIRST_WINDOW;

        loop {
          let start: u64 = file.get_length().saturating_sub(window);
          let (tail, end) = Self::collect(&file, start, query)?;

          if tail.count_left_out() > 0 || start == 0 {
            break (tail, end, start == 0);
          }

          window = window.saturating_mul(4);
        }
      }
    };

    match (tail.count_left_out(), is_whole) {
      (0, _) => {}
      (left, true) => notes.push(format!(
        "{left} earlier records left out; ask more lines, or pass a mark as after"
      )),
      (left, false) => notes.push(format!(
        "{left} or more earlier records left out; ask more lines, or pass a mark as after"
      )),
    }

    if tail.get_records().is_empty() {
      notes.push(String::from("No record matches"));
    }

    let records = tail.get_records().iter().map(ToString::to_string);

    Ok(Self::describe(
      &file,
      &file.create_mark(end),
      notes.into_iter().chain(records),
    ))
  }

  /// The newest game log's warnings and errors, since the game started or after `after` (`GameErrors`), with its path
  /// and the mark to read on from.
  ///
  /// # Errors
  ///
  /// Returns why no log can be read.
  pub(crate) fn read_errors(&self, after: Option<&GameLogMark>) -> XrfResult<String> {
    let file: GameLogFile = self.open_newest()?;
    let (start, note) = after.map_or((0, None), |after| file.resolve(after));
    let mut errors: GameErrors = GameErrors::default();
    let mut records: LogRecords<BufReader<&File>> = file.read_records(start)?;

    for record in records.by_ref() {
      errors.keep(record);
    }

    let mark: GameLogMark = file.create_mark(records.get_end());

    Ok(Self::describe(
      &file,
      &mark,
      note.into_iter().chain([errors.describe()]),
    ))
  }

  /// What a game that is gone left in its log: each panic whole, then its last error records. The log is the one
  /// `process` wrote where it is known and found, else the newest.
  pub(crate) fn describe_end(&self, process: Option<u32>) -> String {
    let found: Option<PathBuf> = process
      .and_then(|process| self.find_newest(|name| name.ends_with(&format!(".{process}.log"))))
      .or_else(|| self.find_newest(|_| true));
    let Some(path) = found else {
      return String::from("It wrote no log the bridge can find");
    };

    match Self::read_end(path.clone()) {
      Ok((panics, errors)) if panics.is_empty() && errors.get_records().is_empty() => {
        format!("Its log '{}' holds no error", path.display())
      }
      Ok((panics, errors)) => {
        let records: Vec<String> = panics
          .iter()
          .chain(errors.get_records())
          .map(ToString::to_string)
          .collect();

        format!(
          "Its log '{}' ends with these errors:\n{}",
          path.display(),
          records.join("\n")
        )
      }
      Err(error) => format!("Its log '{}' does not read: {error}", path.display()),
    }
  }

  /// The log at `path`'s first panics whole and its last error records within [`Self::LAST_ERROR_LINES`].
  ///
  /// # Errors
  ///
  /// Returns why it cannot be read.
  fn read_end(path: PathBuf) -> XrfResult<(Vec<LogRecord>, GameLogTail)> {
    let file: GameLogFile = GameLogFile::open(path)?;
    let mut panics: Vec<LogRecord> = Vec::new();
    let mut errors: GameLogTail = GameLogTail::new(Self::LAST_ERROR_LINES);

    for record in file.read_records(0)? {
      if record.get_level() != Level::Error {
        continue;
      }

      if !record.get_text().starts_with(LogPanic::PREFIX) {
        errors.keep(record);
      } else if panics.len() < GameErrors::MOST_PANICS {
        panics.push(record);
      }
    }

    Ok((panics, errors))
  }

  /// The records `query` keeps from `start` to the log's end, and where the line after the last read starts.
  ///
  /// # Errors
  ///
  /// Returns why the log cannot be read.
  fn collect(file: &GameLogFile, start: u64, query: &GameLogQuery) -> XrfResult<(GameLogTail, u64)> {
    let mut tail: GameLogTail = GameLogTail::new(query.lines);
    let mut records: LogRecords<BufReader<&File>> = file.read_records(start)?;

    for record in records.by_ref() {
      if query.keeps(&record) {
        tail.keep(record);
      }
    }

    Ok((tail, records.get_end()))
  }

  /// An answer of `file` read up to `mark`: its path, the mark, then `lines`.
  fn describe(file: &GameLogFile, mark: &GameLogMark, lines: impl Iterator<Item = String>) -> String {
    let mut answer: String = format!("Log: {}\nMark: {mark}", file.get_path().display());

    for line in lines {
      answer.push('\n');
      answer.push_str(&line);
    }

    answer
  }

  /// The newest game log, opened.
  ///
  /// # Errors
  ///
  /// Returns that the game wrote none, or it cannot be opened.
  fn open_newest(&self) -> XrfResult<GameLogFile> {
    let path: PathBuf = self
      .find_newest(|_| true)
      .ok_or_else(|| XrfError::new_not_found_error("the game has written no log yet"))?;

    GameLogFile::open(path)
  }

  /// The game log last written whose name `is_named` takes.
  fn find_newest(&self, is_named: impl Fn(&str) -> bool) -> Option<PathBuf> {
    self
      .directories
      .iter()
      .filter_map(|directory| fs::read_dir(directory).ok())
      .flatten()
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .filter(|path| Self::is_game_log(path) && path.file_name().and_then(|name| name.to_str()).is_some_and(&is_named))
      .max_by_key(|path| {
        fs::metadata(path)
          .and_then(|metadata| metadata.modified())
          .unwrap_or(SystemTime::UNIX_EPOCH)
      })
  }

  fn is_game_log(path: &Path) -> bool {
    let is_log: bool = path
      .extension()
      .is_some_and(|extension| extension.eq_ignore_ascii_case("log"));

    is_log
      && path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(Self::PREFIX))
  }
}

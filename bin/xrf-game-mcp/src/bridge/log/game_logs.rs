use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use log::Level;
use xrf_directories::DataDirectories;
use xrf_error::{XrfError, XrfResult};
use xrf_logging::{LogPanic, LogRecords};

use crate::bridge::log::game_errors::GameErrors;
use crate::bridge::log::game_log_end::GameLogEnd;
use crate::bridge::log::game_log_file::GameLogFile;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_opened::GameLogOpened;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::bridge::log::game_log_read::GameLogRead;
use crate::bridge::log::game_log_start::GameLogStart;
use crate::bridge::log::game_log_tail::GameLogTail;

/// Game log files read from disk, so hung or crashed games still have readable logs. Logs are read record by record
/// (`LogRecords`) regardless of size. With a driven game the read uses that process's log; otherwise the log a found
/// mark names, else the newest. The answer's first line says which.
pub struct GameLogs {
  /// Game log directories, best first.
  directories: Vec<PathBuf>,
}

impl GameLogs {
  /// Game local data identifier, naming the fallback directory for logs and the attach file.
  pub(crate) const IDENTIFIER: &'static str = "com.xrf.game";

  /// Prefix of every game log name; the bridge's own (`GameBridgeLogSetup::LOG_NAME`) and other applications' logs
  /// beside them never have it.
  pub(crate) const PREFIX: &'static str = "xrf-game.";

  /// Initial tail read window from the log's end, quadrupled until it holds enough; covers a few thousand records in
  /// milliseconds.
  const FIRST_WINDOW: u64 = 256 * 1024;

  /// Error record lines included beside panics for a dead game.
  const LAST_ERROR_LINES: usize = 40;

  /// Locates the log directories as the game does: beside the executables, else its local data directory.
  pub fn locate() -> Self {
    Self {
      directories: Self::locate_directories(),
    }
  }

  /// Returns the game's log directories, best first: `appdata/logs` beside the executables, else its local data's.
  pub(crate) fn locate_directories() -> Vec<PathBuf> {
    DataDirectories::for_identifier(Self::IDENTIFIER).get_logs_directories()
  }

  /// Creates logs over `directories` only, for tests.
  pub fn new(directories: Vec<PathBuf>) -> Self {
    Self { directories }
  }

  /// Reads `query` records from the log of `driven`'s process, or the marked or newest log when none is driven, with
  /// the log path and the next mark. Without a mark it reads back from the end, widening its window until it has enough
  /// lines or reaches the top; with one it reads from the mark.
  ///
  /// # Errors
  ///
  /// Returns an error when no log exists or it cannot be read.
  pub(crate) fn read(&self, query: &GameLogQuery, driven: Option<u32>) -> XrfResult<String> {
    let opened: GameLogOpened = self.open(driven, query.after.as_ref())?;
    let file: &GameLogFile = &opened.file;
    let mut notes: Vec<String> = Vec::new();
    let read: GameLogRead = match &query.after {
      Some(after) => {
        let start: GameLogStart = file.resolve(after);

        notes.extend(start.note);

        GameLogRead {
          is_whole: true,
          ..Self::collect(file, start.offset, query)?
        }
      }
      None => {
        let mut window: u64 = Self::FIRST_WINDOW;

        loop {
          let read: GameLogRead = Self::collect(file, file.get_length().saturating_sub(window), query)?;

          if read.tail.count_left_out() > 0 || read.is_whole {
            break read;
          }

          window = window.saturating_mul(4);
        }
      }
    };

    match (read.tail.count_left_out(), read.is_whole) {
      (0, _) => {}
      (left, true) => notes.push(format!(
        "{left} earlier records left out; ask more lines, or pass a mark as after"
      )),
      (left, false) => notes.push(format!(
        "{left} or more earlier records left out; ask more lines, or pass a mark as after"
      )),
    }

    if read.tail.get_records().is_empty() {
      notes.push(String::from("No record matches"));
    }

    let records = read.tail.get_records().iter().map(ToString::to_string);

    Ok(Self::describe(
      &opened,
      &file.create_mark(read.end),
      notes.into_iter().chain(records),
    ))
  }

  /// Reads warnings and errors (`GameErrors`) from `driven`'s log, or the marked or newest log, since start or after
  /// `after`, with the log path and the next mark.
  ///
  /// # Errors
  ///
  /// Returns an error when no log can be read.
  pub(crate) fn read_errors(&self, after: Option<&GameLogMark>, driven: Option<u32>) -> XrfResult<String> {
    let opened: GameLogOpened = self.open(driven, after)?;
    let file: &GameLogFile = &opened.file;
    let start: GameLogStart = after.map_or(GameLogStart { offset: 0, note: None }, |after| file.resolve(after));
    let mut errors: GameErrors = GameErrors::default();
    let mut records: LogRecords<BufReader<&File>> = file.read_records(start.offset)?;

    for record in records.by_ref() {
      errors.keep(record);
    }

    let mark: GameLogMark = file.create_mark(records.get_end());

    Ok(Self::describe(
      &opened,
      &mark,
      start.note.into_iter().chain([errors.describe()]),
    ))
  }

  /// Describes a departed game's log end: each panic whole, then its last error records, from `process`'s log, else the
  /// newest.
  pub(crate) fn describe_end(&self, process: u32) -> String {
    let found: Option<PathBuf> = self
      .find_newest(|name| Self::is_process_log(name, process))
      .or_else(|| self.find_newest(|_| true));
    let Some(path) = found else {
      return String::from("It wrote no log the bridge can find");
    };

    match Self::read_end(path.clone()) {
      Ok(end) if end.panics.is_empty() && end.errors.get_records().is_empty() => {
        format!("Its log '{}' holds no error", path.display())
      }
      Ok(end) => {
        let records: Vec<String> = end
          .panics
          .iter()
          .chain(end.errors.get_records())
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

  /// Opens the log a read uses, by the type's rule.
  ///
  /// # Errors
  ///
  /// Returns an error when the relevant game wrote no log or it cannot be opened.
  fn open(&self, driven: Option<u32>, after: Option<&GameLogMark>) -> XrfResult<GameLogOpened> {
    if let Some(process) = driven {
      let path: PathBuf = self
        .find_newest(|name| Self::is_process_log(name, process))
        .ok_or_else(|| XrfError::not_found(format!("the driven game (process {process}) has written no log yet")))?;

      return Ok(GameLogOpened {
        file: GameLogFile::open(path)?,
        source: format!("the driven game's, process {process}"),
      });
    }

    if let Some(path) = after.and_then(|after| self.find_newest(|name| name == after.file)) {
      return Ok(GameLogOpened {
        file: GameLogFile::open(path)?,
        source: String::from("the one the mark names; no game is driven"),
      });
    }

    let path: PathBuf = self
      .find_newest(|_| true)
      .ok_or_else(|| XrfError::not_found("the game has written no log yet"))?;

    Ok(GameLogOpened {
      file: GameLogFile::open(path)?,
      source: String::from("the newest; no game is driven"),
    })
  }

  /// Reads the first panics whole and the last error records within [`Self::LAST_ERROR_LINES`] from the log at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be read.
  fn read_end(path: PathBuf) -> XrfResult<GameLogEnd> {
    let file: GameLogFile = GameLogFile::open(path)?;
    let mut end: GameLogEnd = GameLogEnd {
      panics: Vec::new(),
      errors: GameLogTail::new(Self::LAST_ERROR_LINES),
    };

    for record in file.read_records(0)? {
      if record.get_level() != Level::Error {
        continue;
      }

      if !record.get_text().starts_with(LogPanic::PREFIX) {
        end.errors.keep(record);
      } else if end.panics.len() < GameErrors::MOST_PANICS {
        end.panics.push(record);
      }
    }

    Ok(end)
  }

  /// Collects `query`'s records from `start` to the log's end, with the offset after the last line read.
  ///
  /// # Errors
  ///
  /// Returns an error when the log cannot be read.
  fn collect(file: &GameLogFile, start: u64, query: &GameLogQuery) -> XrfResult<GameLogRead> {
    let mut tail: GameLogTail = GameLogTail::new(query.lines);
    let mut records: LogRecords<BufReader<&File>> = file.read_records(start)?;

    for record in records.by_ref() {
      if query.keeps(&record) {
        tail.keep(record);
      }
    }

    Ok(GameLogRead {
      tail,
      end: records.get_end(),
      is_whole: start == 0,
    })
  }

  /// Formats an answer from `opened` up to `mark`: path and description, the mark, then `lines`.
  fn describe(opened: &GameLogOpened, mark: &GameLogMark, lines: impl Iterator<Item = String>) -> String {
    let mut answer: String = format!(
      "Log: {} ({})\nMark: {mark}",
      opened.file.get_path().display(),
      opened.source
    );

    for line in lines {
      answer.push('\n');
      answer.push_str(&line);
    }

    answer
  }

  /// Returns whether log `name` belongs to game process `process`.
  fn is_process_log(name: &str, process: u32) -> bool {
    name.ends_with(&format!(".{process}.log"))
  }

  /// Finds the most recently written game log whose name `is_named` accepts.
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

  /// Returns whether `path` is a game log by name.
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

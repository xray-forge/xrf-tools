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

/// The game's log files as the bridge reads them from disk, so a game that hung or crashed still has its log read. A
/// log is read as its records (`LogRecords`), one at a time, whatever its size.
///
/// Which log a read takes: while a game is driven, the log that game's process writes, whatever other games write
/// beside it; with none driven, the log a mark names where it is given and found, else the newest. The answer's first
/// line says which.
pub struct GameLogs {
  /// Where the game writes its logs, best first.
  directories: Vec<PathBuf>,
}

impl GameLogs {
  /// The game's local data identifier, which names the folder its logs and attach file fall back to.
  pub(crate) const IDENTIFIER: &'static str = "com.xrf.game";

  /// What every game log's name starts with; the bridge's own never does.
  pub(crate) const PREFIX: &'static str = "xrf-game.";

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

  /// The records `query` asks for of the log of `driven`, the driven game's process, or of the log its mark names or
  /// the newest while none is driven, with the log's path and the mark to read on from.
  ///
  /// Without a mark it reads back from the log's end, widening its window until it holds the lines asked for or reaches
  /// the top; with one, from the mark.
  ///
  /// # Errors
  ///
  /// Returns why no log can be read: the game never wrote one, or it cannot be read.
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

  /// The warnings and errors of the log of `driven`, or of the log `after` names or the newest while none is driven,
  /// since the game started or after `after` (`GameErrors`), with its path and the mark to read on from.
  ///
  /// # Errors
  ///
  /// Returns why no log can be read.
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

  /// What a game that is gone left in its log: each panic whole, then its last error records. The log is the one
  /// `process` wrote where it is found, else the newest.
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

  /// The log a read takes, as the type's rule says, opened.
  ///
  /// # Errors
  ///
  /// Returns that the driven game, or any game while none is driven, wrote no log, or that it cannot be opened.
  fn open(&self, driven: Option<u32>, after: Option<&GameLogMark>) -> XrfResult<GameLogOpened> {
    if let Some(process) = driven {
      let path: PathBuf = self
        .find_newest(|name| Self::is_process_log(name, process))
        .ok_or_else(|| {
          XrfError::new_not_found_error(format!("the driven game (process {process}) has written no log yet"))
        })?;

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
      .ok_or_else(|| XrfError::new_not_found_error("the game has written no log yet"))?;

    Ok(GameLogOpened {
      file: GameLogFile::open(path)?,
      source: String::from("the newest; no game is driven"),
    })
  }

  /// The log at `path`'s first panics whole and its last error records within [`Self::LAST_ERROR_LINES`].
  ///
  /// # Errors
  ///
  /// Returns why it cannot be read.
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

  /// The records `query` keeps from `start` to the log's end, and where the line after the last read starts.
  ///
  /// # Errors
  ///
  /// Returns why the log cannot be read.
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

  /// An answer of `opened` read up to `mark`: its path and which log it is, the mark, then `lines`.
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

  /// Whether the log named `name` is the one the game's process `process` writes.
  fn is_process_log(name: &str, process: u32) -> bool {
    name.ends_with(&format!(".{process}.log"))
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

  /// Whether `path` is a game log by its name.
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

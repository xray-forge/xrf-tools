use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_logging::LogRecords;

use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_start::GameLogStart;

/// One game log opened for a read: its path, its name, which a mark names it by, and its length as it was opened.
pub(crate) struct GameLogFile {
  /// Where it lies.
  path: PathBuf,
  /// Its file name, as a mark names it.
  name: String,
  /// The file, opened for reading.
  file: File,
  /// Its length as it was opened.
  length: u64,
}

impl GameLogFile {
  /// The log at `path`, opened for reading.
  ///
  /// # Errors
  ///
  /// Returns why it cannot be opened.
  pub(crate) fn open(path: PathBuf) -> XrfResult<Self> {
    let file: File = File::open(&path)?;
    let length: u64 = file.metadata()?.len();

    Ok(Self {
      name: path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
      path,
      file,
      length,
    })
  }

  /// Where it lies.
  pub(crate) fn get_path(&self) -> &Path {
    &self.path
  }

  /// Its length as it was opened; a running game's log grows after.
  pub(crate) fn get_length(&self) -> u64 {
    self.length
  }

  /// Where a read after `after` starts: where the mark names this file at a place it holds, that place; where it names
  /// another file, or a place past this one's end, the top, said so.
  pub(crate) fn resolve(&self, after: &GameLogMark) -> GameLogStart {
    if after.file != self.name {
      return GameLogStart {
        offset: 0,
        note: Some(format!(
          "The log is another file now, a new game's: the mark named '{}'; read from its top",
          after.file
        )),
      };
    }

    if after.offset > self.length {
      return GameLogStart {
        offset: 0,
        note: Some(String::from("The log is shorter than the mark: read from its top")),
      };
    }

    GameLogStart {
      offset: after.offset,
      note: None,
    }
  }

  /// The mark of this file at `offset`.
  pub(crate) fn create_mark(&self, offset: u64) -> GameLogMark {
    GameLogMark {
      file: self.name.clone(),
      offset,
    }
  }

  /// Its records from `offset`, a place a record starts at or within one, whose rest is skipped.
  ///
  /// # Errors
  ///
  /// Returns why the file cannot be read from there.
  pub(crate) fn read_records(&self, offset: u64) -> XrfResult<LogRecords<BufReader<&File>>> {
    let mut file: &File = &self.file;

    file.seek(SeekFrom::Start(offset))?;

    Ok(LogRecords::new(BufReader::new(file), offset))
  }
}

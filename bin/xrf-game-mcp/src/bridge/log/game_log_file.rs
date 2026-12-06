use std::fs::File;
use std::io::{BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_logging::LogRecords;

use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_start::GameLogStart;

/// Game log opened for reading: path, file name used by marks, and length at opening.
pub(crate) struct GameLogFile {
  /// Path.
  path: PathBuf,
  /// File name, as marks name it.
  name: String,
  /// Open file.
  file: File,
  /// Length at opening.
  length: u64,
}

impl GameLogFile {
  /// Opens the log at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be opened.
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

  /// Returns the path.
  pub(crate) fn get_path(&self) -> &Path {
    &self.path
  }

  /// Returns the length at opening; a running game's log grows afterwards.
  pub(crate) fn get_length(&self) -> u64 {
    self.length
  }

  /// Returns where a read after `after` starts: the mark's offset when it names this file within its length, else the
  /// top with a note.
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

  /// Creates a mark of this file at `offset`.
  pub(crate) fn create_mark(&self, offset: u64) -> GameLogMark {
    GameLogMark {
      file: self.name.clone(),
      offset,
    }
  }

  /// Reads records from `offset`, skipping the rest of a record it falls within.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read from there.
  pub(crate) fn read_records(&self, offset: u64) -> XrfResult<LogRecords<BufReader<&File>>> {
    let mut file: &File = &self.file;

    file.seek(SeekFrom::Start(offset))?;

    Ok(LogRecords::new(BufReader::new(file), offset))
  }
}

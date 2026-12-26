use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;
use xrf_game_state::GameRules;

use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;

/// File of a recording. It is created before the session is read, so an unwritable file stops the load early. The
/// header follows once the opened state names its fields and rules. Every line except a command is flushed at once.
pub(crate) struct GameRecordingFile {
  path: PathBuf,
  /// Header to write first; `None` once written.
  header: Option<GameRecordingHeader>,
  /// Writer of the file; `None` once closed.
  writer: Option<BufWriter<File>>,
}

impl GameRecordingFile {
  /// Creates the recording `path` and its directory, for a session with `header`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be created.
  pub(crate) fn create(path: &Path, header: &GameRecordingHeader) -> XrfResult<Self> {
    if let Some(directory) = path.parent().filter(|directory| !directory.as_os_str().is_empty()) {
      xrf_fs::create_dir_all(directory).map_err(|error| Self::describe(path, &error))?;
    }

    let file: Self = Self {
      path: path.to_path_buf(),
      header: Some(header.clone()),
      writer: Some(BufWriter::new(
        File::create(path).map_err(|error| Self::describe(path, &error))?,
      )),
    };

    log::info!("Recording the session to '{}'", path.display());

    Ok(file)
  }

  /// Writes the header, the file's first line, with the opened state's `fields` and `rules`. Does nothing once written.
  ///
  /// # Errors
  ///
  /// Returns an error when the header is not written.
  pub(crate) fn write_header(&mut self, fields: Vec<String>, rules: GameRules) -> XrfResult<()> {
    let Some(header) = self.header.take() else {
      return Ok(());
    };

    self
      .write(&GameRecordingLine::Header(header.with_opened(fields, rules)))
      .map_err(|error| Self::describe(&self.path, &error))
  }

  pub(crate) fn get_path(&self) -> &Path {
    &self.path
  }

  /// Returns whether the file is open.
  pub(crate) fn is_open(&self) -> bool {
    self.writer.is_some()
  }

  /// Writes `line` and flushes it, unless it is a command. Does nothing once closed.
  ///
  /// # Errors
  ///
  /// Returns the write's error.
  pub(crate) fn write(&mut self, line: &GameRecordingLine) -> std::io::Result<()> {
    let Some(writer) = &mut self.writer else {
      return Ok(());
    };

    serde_json::to_writer(&mut *writer, line)?;
    writer.write_all(b"\n")?;

    if matches!(line, GameRecordingLine::Command { .. }) {
      return Ok(());
    }

    writer.flush()
  }

  /// Creates the error of a recording `path` that failed to write with `error`.
  fn describe(path: &Path, error: &std::io::Error) -> XrfError {
    XrfError::io(
      format!("the recording '{}' cannot be written: {error}", path.display()),
      error.kind(),
    )
  }

  /// Closes the file, and returns whether it was open.
  pub(crate) fn close(&mut self) -> bool {
    self.writer.take().is_some()
  }
}

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_game_state::GameRules;

use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;

/// A recording's file, created before the session it records is read, so a file that cannot be written stops the
/// session's load, and its header written once the session's opened state names its fields and rules
/// (`write_header`). Every line but a command is flushed to disk as it is written.
pub(crate) struct GameRecordingFile {
  path: PathBuf,
  /// The header to write first, until it is written.
  header: Option<GameRecordingHeader>,
  /// Output file writer; `None` once closed.
  writer: Option<BufWriter<File>>,
}

impl GameRecordingFile {
  /// Creates the recording `path`, with its directory, of a session starting as `header` says.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be created.
  pub(crate) fn create(path: &Path, header: &GameRecordingHeader) -> XrfResult<Self> {
    if let Some(directory) = path.parent().filter(|directory| !directory.as_os_str().is_empty()) {
      std::fs::create_dir_all(directory).map_err(|error| Self::describe(path, &error))?;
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

  /// Writes the header naming the opened state's `fields` and `rules`, the file's first line; nothing once written.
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

  /// Returns whether lines are still written.
  pub(crate) fn is_open(&self) -> bool {
    self.writer.is_some()
  }

  /// Writes `line`, flushing to disk for every line except a command; nothing once closed.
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

  /// Returns the error of a recording `path` that is not written for `error`.
  fn describe(path: &Path, error: &std::io::Error) -> XrfError {
    XrfError::io(
      format!("the recording '{}' cannot be written: {error}", path.display()),
      error.kind(),
    )
  }

  /// Closes the file, returning whether it was open.
  pub(crate) fn close(&mut self) -> bool {
    self.writer.take().is_some()
  }
}

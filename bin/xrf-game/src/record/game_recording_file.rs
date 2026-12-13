use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};

use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_recording_line::GameRecordingLine;

/// A recording's file, opened with its header written before the session it records is read, so a file that cannot be
/// written stops the session's load. Every line but a command is flushed to disk as it is written.
pub(crate) struct GameRecordingFile {
  path: PathBuf,
  /// Output file writer; `None` once closed.
  writer: Option<BufWriter<File>>,
}

impl GameRecordingFile {
  /// Creates the recording `path`, with its directory, of a session starting as `header` says.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be created or written.
  pub(crate) fn create(path: &Path, header: &GameRecordingHeader) -> XrfResult<Self> {
    let describe = |error: std::io::Error| {
      XrfError::io(
        format!("the recording '{}' cannot be written: {error}", path.display()),
        error.kind(),
      )
    };

    if let Some(directory) = path.parent().filter(|directory| !directory.as_os_str().is_empty()) {
      std::fs::create_dir_all(directory).map_err(describe)?;
    }

    let mut file: Self = Self {
      path: path.to_path_buf(),
      writer: Some(BufWriter::new(File::create(path).map_err(describe)?)),
    };

    file
      .write(&GameRecordingLine::Header(header.clone()))
      .map_err(describe)?;
    log::info!("Recording the session to '{}'", path.display());

    Ok(file)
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

  /// Closes the file, returning whether it was open.
  pub(crate) fn close(&mut self) -> bool {
    self.writer.take().is_some()
  }
}

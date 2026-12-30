use std::path::Path;

use xray_chunk::ChunkWriter;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

/// Encodes the files of a compile step and writes them staged, so a failed write leaves the old file.
pub(crate) struct CompilerOutput;

impl CompilerOutput {
  /// Writes `bytes` to `path`, creating its directory.
  ///
  /// # Errors
  ///
  /// Returns an error naming `path` when the write fails.
  pub(crate) fn write(path: &Path, bytes: &[u8]) -> XrfResult {
    StagedFile::write_creating_directories(path, bytes)
      .map_err(|error| XrfError::io(format!("{} was not written: {error}", format_path(path)), error.kind()))
  }

  /// Returns the bytes `fill` writes to a chunk writer.
  ///
  /// # Errors
  ///
  /// Returns an error when `fill` fails.
  pub(crate) fn encode(fill: impl FnOnce(&mut ChunkWriter) -> XrfResult) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    fill(&mut writer)?;

    Ok(writer.buffer)
  }
}

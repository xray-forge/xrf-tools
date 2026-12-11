use std::path::Path;

use xrf_chunk::ChunkWriter;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

/// A file a compile step writes: encoded in memory, and staged into a directory so a failed write leaves the file as it
/// was.
pub(crate) struct CompilerOutput;

impl CompilerOutput {
  /// Writes `bytes` to `path`, creating its directory.
  ///
  /// # Errors
  ///
  /// Returns an error naming `path` when the file is not written.
  pub(crate) fn write(path: &Path, bytes: &[u8]) -> XrfResult {
    StagedFile::write_creating_directories(path, bytes)
      .map_err(|error| XrfError::io(format!("{} was not written: {error}", format_path(path)), error.kind()))
  }

  /// What `fill` puts in a chunk writer.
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

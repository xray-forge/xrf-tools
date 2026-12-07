use std::path::Path;

use xrf_error::XrfResult;
use xrf_spawn::SpawnFile;

/// Destination of a finished game spawn: written at its path, or staged for the caller to publish, so an open level
/// and a shared cache see the new file.
pub trait SpawnFileWriter {
  /// Writes or stages `file` for `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written or staged.
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult;
}

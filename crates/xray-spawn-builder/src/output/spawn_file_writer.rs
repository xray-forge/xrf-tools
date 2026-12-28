use std::path::Path;

use xray_spawn::SpawnFile;
use xrf_error::XrfResult;

/// Destination of a finished game spawn. An implementation can write it to its path or stage it for the caller to
/// publish.
pub trait SpawnFileWriter {
  /// Writes or stages `file` for `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written or staged.
  fn write(&mut self, path: &Path, file: &SpawnFile) -> XrfResult;
}

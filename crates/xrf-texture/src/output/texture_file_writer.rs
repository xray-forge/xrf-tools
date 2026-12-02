use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;

/// Destination of finished texture files: written at their path, or staged for the caller to publish so a pair lands
/// together.
pub trait TextureFileWriter {
  /// Writes or stages `file` for `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written or staged.
  fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult;
}

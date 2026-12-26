use std::path::Path;

use xrf_dds::DdsFile;
use xrf_error::XrfResult;

/// Destination of finished texture files, which writes them or stages them so that a pair can be published together.
pub trait TextureFileWriter {
  /// Writes or stages `file` for `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written or staged.
  fn write(&mut self, path: &Path, file: &DdsFile) -> XrfResult;
}

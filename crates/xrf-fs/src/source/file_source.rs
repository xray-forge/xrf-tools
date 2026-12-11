use xrf_error::XrfResult;

use crate::host_path::HostRelativePath;

/// Files a reader looks up by their path below a root, wherever they stand: directories on disk, or a tree whose owner
/// keeps account of every file read, so what a result was made from is known by construction.
pub trait FileSource: Sync {
  /// The bytes of the file at `path`, or `None` where the source holds none there.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it is there but cannot be read.
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>>;

  /// Where the source reads from, as a message names it.
  fn describe(&self) -> String;
}

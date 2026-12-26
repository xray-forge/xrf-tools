use xrf_error::XrfResult;

use crate::host_path::HostRelativePath;

/// Files looked up by their path below a root, from directories or from a tree that records every read.
pub trait FileSource: Sync {
  /// Reads the file at `path`, or returns `None` when the source does not hold it.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it exists but cannot be read.
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>>;

  /// Describes the source's location for messages.
  fn describe(&self) -> String;
}

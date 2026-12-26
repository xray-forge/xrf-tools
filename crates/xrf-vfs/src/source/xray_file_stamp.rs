use std::io::{ErrorKind, Result as IoResult};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use xrf_fs::Metadata;

/// Size and modification time of a loose file when it was read, compared later to detect a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XrayFileStamp {
  size: u64,
  /// `None` when the filesystem keeps no modification time, so only the size is compared.
  modified: Option<SystemTime>,
}

impl XrayFileStamp {
  /// Creates a stamp from a file's metadata.
  pub fn of(metadata: &Metadata) -> Self {
    Self {
      size: metadata.len(),
      modified: metadata.modified().ok(),
    }
  }

  /// Creates a stamp from a file size and a modification time in milliseconds since the epoch, zero when unknown.
  pub fn from_parts(size: u64, modified_ms: u64) -> Self {
    Self {
      size,
      modified: (modified_ms != 0).then(|| UNIX_EPOCH + Duration::from_millis(modified_ms)),
    }
  }

  /// Reads the current stamp of `file`, or returns `None` when nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when the metadata of an existing file cannot be read.
  pub fn read(file: &Path) -> IoResult<Option<Self>> {
    match xrf_fs::metadata(file) {
      Ok(metadata) => Ok(Some(Self::of(&metadata))),
      Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
      Err(error) => Err(error),
    }
  }

  pub fn get_size(&self) -> u64 {
    self.size
  }

  /// Returns the modification time in milliseconds since the epoch, zero when unknown.
  pub fn get_modified_ms(&self) -> u64 {
    self
      .modified
      .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
      .map_or(0, |since| u64::try_from(since.as_millis()).unwrap_or(u64::MAX))
  }

  /// Returns the stamp with its time cut to the millisecond, so it compares equal to one from [`Self::from_parts`].
  pub fn to_milliseconds(self) -> Self {
    Self::from_parts(self.size, self.get_modified_ms())
  }

  /// Returns one number that changes with the size or the modification time: the milliseconds, rotated left by 24 bits,
  /// XOR the size.
  pub fn get_fingerprint(&self) -> u64 {
    self.get_modified_ms().rotate_left(24) ^ self.size
  }
}

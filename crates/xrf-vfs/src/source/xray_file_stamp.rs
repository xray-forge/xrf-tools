use std::io::{ErrorKind, Result as IoResult};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use xrf_fs::Metadata;

/// How a loose file looked on disk when it was read: its size and modification time, compared later to tell whether
/// it changed behind every reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XrayFileStamp {
  size: u64,
  /// `None` where the filesystem keeps no modification time, which leaves the size as the whole comparison.
  modified: Option<SystemTime>,
}

impl XrayFileStamp {
  /// The stamp a file's metadata gives it.
  pub fn of(metadata: &Metadata) -> Self {
    Self {
      size: metadata.len(),
      modified: metadata.modified().ok(),
    }
  }

  /// A stamp kept outside the VFS as a file's `size` and its modification time in milliseconds since the epoch, zero
  /// where unknown.
  pub fn from_parts(size: u64, modified_ms: u64) -> Self {
    Self {
      size,
      modified: (modified_ms != 0).then(|| UNIX_EPOCH + Duration::from_millis(modified_ms)),
    }
  }

  /// The stamp the file at `file` carries now, or `None` where nothing is there.
  ///
  /// # Errors
  ///
  /// Returns an error when something is there and its metadata cannot be read.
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

  /// Returns the stamp with its modification time cut to the millisecond, as a stamp kept outside the VFS carries it
  /// ([`Self::from_parts`]), so the two compare equal for an unchanged file.
  pub fn to_milliseconds(self) -> Self {
    Self::from_parts(self.size, self.get_modified_ms())
  }

  /// Returns the stamp as one number that changes with the size or modification time: milliseconds since the epoch,
  /// zero when unknown, rotated away from the size's low bits.
  pub fn get_fingerprint(&self) -> u64 {
    self.get_modified_ms().rotate_left(24) ^ self.size
  }
}

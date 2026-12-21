use std::io::{ErrorKind, Result as IoResult};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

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

  /// Returns the stamp as one number that changes with the size or modification time, as
  /// [`Self::fingerprint_of`] makes it.
  pub fn get_fingerprint(&self) -> u64 {
    let modified_ms: u64 = self
      .modified
      .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
      .map_or(0, |since| u64::try_from(since.as_millis()).unwrap_or(u64::MAX));

    Self::fingerprint_of(self.size, modified_ms)
  }

  /// One number that changes with a file's `size` or its modification time in milliseconds since the epoch, zero when
  /// unknown: the time rotated away from the size's low bits. A stamp kept outside the VFS is compared through it.
  pub fn fingerprint_of(size: u64, modified_ms: u64) -> u64 {
    modified_ms.rotate_left(24) ^ size
  }
}

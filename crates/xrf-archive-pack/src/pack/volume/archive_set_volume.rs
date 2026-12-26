use xrf_error::XrfResult;

use crate::pack::volume::ArchiveEncodedEntry;

/// One volume of a set while it is being written.
pub(crate) trait ArchiveSetVolume {
  type Entry: ArchiveEncodedEntry;
  /// Position of a payload in this volume, meaningless in another one.
  type Location: Copy;

  /// Returns the most bytes the closed volume can take if `name` is added, with `entry` as its payload or as an alias
  /// when `None`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name the format cannot record.
  fn measure_with(&self, name: &str, entry: Option<&Self::Entry>) -> XrfResult<u64>;

  /// Writes an entry's payload and row, and returns the position of the payload.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an entry the volume cannot record, and an IO error when the write fails.
  fn write_entry(&mut self, name: &str, entry: &Self::Entry) -> XrfResult<Self::Location>;

  /// Writes the row of an entry whose payload this volume already holds at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name the format cannot record.
  fn write_alias(&mut self, name: &str, location: &Self::Location) -> XrfResult;

  /// Finishes the volume and returns its size in bytes.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a write fails.
  fn close(self) -> XrfResult<u64>;
}

use xrf_error::XrfResult;

use crate::pack::volume::ArchiveEncodedEntry;

/// One volume of a set while it is being written.
pub(crate) trait ArchiveSetVolume {
  type Entry: ArchiveEncodedEntry;
  /// Where a payload lies in this volume, which an entry of the same contents is written from. It means nothing in
  /// another volume.
  type Location: Copy;

  /// The most bytes the volume takes once closed, were `name` written to it too: with its `entry`, or without one for
  /// an alias.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a name the format cannot record.
  fn measure_with(&self, name: &str, entry: Option<&Self::Entry>) -> XrfResult<u64>;

  /// Writes an entry's payload and its row, and returns where the payload lies.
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

  /// Writes what closes the volume and returns the bytes it takes.
  ///
  /// # Errors
  ///
  /// Returns an IO error when a write fails.
  fn close(self) -> XrfResult<u64>;
}

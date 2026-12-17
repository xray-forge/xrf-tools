use std::path::Path;

use xrf_error::XrfResult;

use crate::pack::volume::{ArchiveEncodedEntry, ArchiveSetVolume};

/// What differs between the volume formats a set can be written in. [`crate::pack::volume::ArchiveVolumeWriter`] does
/// the rest for all of them: where each entry lands, what is shared, when a volume is full, and what is said of it.
pub(crate) trait ArchiveSetFormat: Sync {
  /// What encoding keeps from one entry to the next. Every worker has its own.
  type Encoder: Default;
  type Entry: ArchiveEncodedEntry + Send;
  type Volume: ArchiveSetVolume<Entry = Self::Entry>;

  /// Encodes one entry as a volume will store it. The answer never depends on the entries encoded before it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a file larger than an entry of this format can describe.
  fn encode(&self, encoder: &mut Self::Encoder, name: &str, contents: Vec<u8>) -> XrfResult<Self::Entry>;

  /// Creates a volume at `path`, over any already there, with everything each volume of the set repeats.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be created or written.
  fn create_volume(&self, path: &Path) -> XrfResult<Self::Volume>;
}

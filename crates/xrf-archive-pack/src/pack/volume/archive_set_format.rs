use std::path::Path;

use xrf_error::XrfResult;

use crate::pack::volume::{ArchiveEncodedEntry, ArchiveSetVolume};

/// Operations that differ between the volume formats of a set. [`crate::pack::volume::ArchiveVolumeWriter`] does
/// everything the formats share.
pub(crate) trait ArchiveSetFormat: Sync {
  /// State an encoder keeps between entries, one per worker.
  type Encoder: Default;
  type Entry: ArchiveEncodedEntry + Send;
  type Volume: ArchiveSetVolume<Entry = Self::Entry>;

  /// Encodes one entry as a volume will store it. The result never depends on earlier entries.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a file larger than an entry of this format can describe.
  fn encode(&self, encoder: &mut Self::Encoder, name: &str, contents: Vec<u8>) -> XrfResult<Self::Entry>;

  /// Creates a volume at `path`, replacing any file there, and writes the parts every volume of the set repeats.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be created or written.
  fn create_volume(&self, path: &Path) -> XrfResult<Self::Volume>;
}

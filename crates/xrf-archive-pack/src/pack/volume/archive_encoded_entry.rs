use crate::pack::ArchivePackEntryOutcome;

/// One entry read, checksummed and encoded, whatever volume it is written to. Workers can therefore encode entries
/// ahead of the writer.
pub(crate) trait ArchiveEncodedEntry {
  /// Returns the bytes as read.
  fn get_contents(&self) -> &[u8];

  /// Returns the CRC32 of the contents.
  fn get_crc(&self) -> u32;

  /// Returns the bytes the payload takes in a volume.
  fn get_size_compressed(&self) -> u64;

  /// Returns how the payload is stored: compressed, stored, reverted or empty.
  fn get_outcome(&self) -> ArchivePackEntryOutcome<'static>;
}

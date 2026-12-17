use crate::pack::ArchivePackEntryOutcome;

/// One entry read, checksummed and encoded: everything about it that does not depend on where it lands.
///
/// Encoding reads nothing the volume writer holds, so entries are encoded ahead on every worker while the writer places
/// them in order; the volumes come out the same either way.
pub(crate) trait ArchiveEncodedEntry {
  /// The bytes as read, which a later identical entry is compared against.
  fn get_contents(&self) -> &[u8];

  /// CRC32 of the contents.
  fn get_crc(&self) -> u32;

  /// Bytes its payload takes in a volume.
  fn get_size_compressed(&self) -> u64;

  /// How the payload came to be: stored, empty, reverted or compressed.
  fn get_outcome(&self) -> ArchivePackEntryOutcome<'static>;
}

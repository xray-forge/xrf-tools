/// Storage of a volume's name table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchiveNameTableCoding {
  /// Uncompressed rows.
  Plain,
  /// LZH-compressed rows, marked by the compression bit of the chunk id.
  Compressed,
  /// LZH-compressed rows enciphered with a Shadow of Chornobyl key. No flag marks it; the volume only lacks metadata.
  Enciphered,
}

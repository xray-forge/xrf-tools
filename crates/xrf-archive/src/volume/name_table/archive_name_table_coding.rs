/// How a volume stores its name table, which decides how the table is read back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ArchiveNameTableCoding {
  /// Rows as they stand.
  Plain,
  /// Rows LZH-compressed, as the chunk id's compression bit declares.
  Compressed,
  /// Rows LZH-compressed and then enciphered under one of Shadow of Chornobyl's keys, which nothing in the chunk
  /// declares: the volume's lack of metadata is what says so.
  Enciphered,
}

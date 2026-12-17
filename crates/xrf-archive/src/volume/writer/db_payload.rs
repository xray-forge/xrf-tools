/// One file's payload as a `.db` volume stores it, borrowed from whoever encoded it.
#[derive(Clone, Copy, Debug)]
pub struct DbPayload<'p> {
  /// The bytes the volume holds: LZO-compressed, or the file as read. The reader tells the two apart by the sizes alone.
  pub stored: &'p [u8],
  /// Bytes the file unpacks to.
  pub size_real: u32,
  /// CRC32 of the unpacked bytes ([`crate::ArchiveFileDescriptor::crc_of`]).
  pub crc: u32,
}

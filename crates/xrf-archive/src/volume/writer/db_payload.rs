/// Payload of one file as a `.db` volume stores it.
#[derive(Clone, Copy, Debug)]
pub struct DbPayload<'p> {
  /// Bytes to store, LZO-compressed or raw. A reader tells the two apart only by comparing the sizes.
  pub stored: &'p [u8],
  /// Unpacked size in bytes.
  pub size_real: u32,
  /// CRC32 of the unpacked bytes ([`crate::ArchiveFileDescriptor::crc_of`]).
  pub crc: u32,
}

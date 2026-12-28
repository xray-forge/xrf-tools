use xrf_bytes::LittleEndian;

use crate::xrfdb::xrfdb_constants::{XRFDB_MAGIC, XRFDB_VERSION};

/// Fixed fields at the start of an `.xrfdb` volume, before its mount prefix.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct XrfdbHeader {
  pub(super) version: u32,
  /// Unpacked bytes of every block but an entry's last.
  pub(super) block_size: u32,
  /// Offset of the file list, zero until the volume is finished.
  pub(super) table_offset: u64,
  /// Stored bytes of the file list, equal to its unpacked size when it is raw.
  pub(super) table_size_compressed: u64,
  pub(super) table_size_real: u64,
  /// CRC32 of the unpacked file list.
  pub(super) table_crc: u32,
  pub(super) mount_prefix_size: u32,
}

impl XrfdbHeader {
  /// Bytes of the header, its magic included.
  pub(super) const SIZE: usize = 48;

  /// Creates the header of an unfinished volume.
  pub(super) fn new(block_size: u32, mount_prefix_size: u32) -> Self {
    Self {
      version: XRFDB_VERSION,
      block_size,
      mount_prefix_size,
      ..Self::default()
    }
  }

  /// Decodes the fields without checking them.
  pub(super) fn from_bytes(bytes: &[u8; Self::SIZE]) -> Self {
    Self {
      version: LittleEndian::read_u32(&bytes[8..]),
      block_size: LittleEndian::read_u32(&bytes[12..]),
      table_offset: LittleEndian::read_uint(&bytes[16..], 8),
      table_size_compressed: LittleEndian::read_uint(&bytes[24..], 8),
      table_size_real: LittleEndian::read_uint(&bytes[32..], 8),
      table_crc: LittleEndian::read_u32(&bytes[40..]),
      mount_prefix_size: LittleEndian::read_u32(&bytes[44..]),
    }
  }

  pub(super) fn to_bytes(self) -> [u8; Self::SIZE] {
    let mut bytes: [u8; Self::SIZE] = [0; Self::SIZE];

    bytes[..8].copy_from_slice(&XRFDB_MAGIC);
    LittleEndian::write_u32(&mut bytes[8..], self.version);
    LittleEndian::write_u32(&mut bytes[12..], self.block_size);
    LittleEndian::write_uint(&mut bytes[16..], self.table_offset, 8);
    LittleEndian::write_uint(&mut bytes[24..], self.table_size_compressed, 8);
    LittleEndian::write_uint(&mut bytes[32..], self.table_size_real, 8);
    LittleEndian::write_u32(&mut bytes[40..], self.table_crc);
    LittleEndian::write_u32(&mut bytes[44..], self.mount_prefix_size);

    bytes
  }

  /// Returns the lowest offset a payload may have, after these fields and the mount prefix.
  pub(super) fn get_payloads_offset(&self) -> u64 {
    Self::SIZE as u64 + u64::from(self.mount_prefix_size)
  }
}

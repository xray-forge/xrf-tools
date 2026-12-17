use xrf_chunk::XrayBytes;

use crate::xrfdb::xrfdb_constants::{XRFDB_MAGIC, XRFDB_VERSION};

/// The fixed fields an `.xrfdb` volume opens with, its mount prefix following them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct XrfdbHeader {
  pub(super) version: u32,
  /// Unpacked bytes every block but an entry's last holds.
  pub(super) block_size: u32,
  /// Where the file list starts, zero until the volume is finished.
  pub(super) table_offset: u64,
  /// Bytes the file list takes in the volume, where it is stored raw as many as it unpacks to.
  pub(super) table_size_compressed: u64,
  pub(super) table_size_real: u64,
  /// CRC32 of the unpacked file list.
  pub(super) table_crc: u32,
  pub(super) mount_prefix_size: u32,
}

impl XrfdbHeader {
  /// Bytes the header takes, its magic included.
  pub(super) const SIZE: usize = 48;

  /// A header of this version with nothing said yet.
  pub(super) fn new(block_size: u32, mount_prefix_size: u32) -> Self {
    Self {
      version: XRFDB_VERSION,
      block_size,
      mount_prefix_size,
      ..Self::default()
    }
  }

  /// The fields as stored, whatever they say: only the magic was looked at before.
  pub(super) fn from_bytes(bytes: &[u8; Self::SIZE]) -> Self {
    Self {
      version: XrayBytes::read_u32(&bytes[8..]),
      block_size: XrayBytes::read_u32(&bytes[12..]),
      table_offset: XrayBytes::read_uint(&bytes[16..], 8),
      table_size_compressed: XrayBytes::read_uint(&bytes[24..], 8),
      table_size_real: XrayBytes::read_uint(&bytes[32..], 8),
      table_crc: XrayBytes::read_u32(&bytes[40..]),
      mount_prefix_size: XrayBytes::read_u32(&bytes[44..]),
    }
  }

  pub(super) fn to_bytes(self) -> [u8; Self::SIZE] {
    let mut bytes: [u8; Self::SIZE] = [0; Self::SIZE];

    bytes[..8].copy_from_slice(&XRFDB_MAGIC);
    XrayBytes::write_u32(&mut bytes[8..], self.version);
    XrayBytes::write_u32(&mut bytes[12..], self.block_size);
    XrayBytes::write_uint(&mut bytes[16..], self.table_offset, 8);
    XrayBytes::write_uint(&mut bytes[24..], self.table_size_compressed, 8);
    XrayBytes::write_uint(&mut bytes[32..], self.table_size_real, 8);
    XrayBytes::write_u32(&mut bytes[40..], self.table_crc);
    XrayBytes::write_u32(&mut bytes[44..], self.mount_prefix_size);

    bytes
  }

  /// Where payloads may start: past these fields and the mount prefix.
  pub(super) fn get_payloads_offset(&self) -> u64 {
    Self::SIZE as u64 + u64::from(self.mount_prefix_size)
  }
}

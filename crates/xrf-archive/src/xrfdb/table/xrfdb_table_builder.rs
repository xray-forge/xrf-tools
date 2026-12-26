use xrf_chunk::FormatWidth;
use xrf_error::XrfResult;

use crate::xrfdb::payload::XrfdbPayloadLocation;

/// Builds the file list of a volume being written.
#[derive(Default)]
pub(in crate::xrfdb) struct XrfdbTableBuilder {
  block_count: usize,
  /// Stored block sizes, already encoded.
  blocks: Vec<u8>,
  rows: Vec<u8>,
}

impl XrfdbTableBuilder {
  /// Bytes of the block count at the start of the list.
  const BLOCK_COUNT_SIZE: u64 = size_of::<u32>() as u64;

  /// Bytes of one block's stored size.
  const BLOCK_SIZE: u64 = size_of::<u32>() as u64;

  /// Bytes of a row without its name: the payload fields and the name's length.
  const ROW_FIELDS_SIZE: u64 = 35;

  /// Returns the bytes a row `name` with `blocks` new blocks adds to the list.
  pub(in crate::xrfdb) fn measure_row(name: &str, blocks: usize) -> u64 {
    Self::ROW_FIELDS_SIZE + name.len() as u64 + blocks as u64 * Self::BLOCK_SIZE
  }

  /// Returns the current unpacked size of the list in bytes.
  pub(in crate::xrfdb) fn get_size(&self) -> u64 {
    Self::BLOCK_COUNT_SIZE + self.blocks.len() as u64 + self.rows.len() as u64
  }

  /// Adds the blocks of a payload and returns the position of the first.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the volume holds more blocks than a row can address.
  pub(in crate::xrfdb) fn push_blocks(&mut self, sizes: &[usize]) -> XrfResult<u32> {
    let first: u32 = u32::narrow(self.block_count, "archive block count")?;

    u32::narrow(self.block_count + sizes.len(), "archive block count")?;

    for size in sizes {
      self
        .blocks
        .extend_from_slice(&u32::narrow(*size, "archive block size")?.to_le_bytes());
    }

    self.block_count += sizes.len();

    Ok(first)
  }

  /// Adds the row of an entry whose payload lies at `location`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is longer than a row can hold.
  pub(in crate::xrfdb) fn push_row(&mut self, name: &str, location: &XrfdbPayloadLocation) -> XrfResult {
    let name_size: u16 = u16::narrow(name.len(), "archive entry name")?;

    self.rows.extend_from_slice(&location.code.to_le_bytes());
    self.rows.extend_from_slice(&location.crc.to_le_bytes());
    self.rows.extend_from_slice(&location.offset.to_le_bytes());
    self.rows.extend_from_slice(&location.size_compressed.to_le_bytes());
    self.rows.extend_from_slice(&location.size_real.to_le_bytes());
    self.rows.extend_from_slice(&location.first_block.to_le_bytes());
    self.rows.extend_from_slice(&name_size.to_le_bytes());
    self.rows.extend_from_slice(name.as_bytes());

    Ok(())
  }

  /// Returns the unpacked bytes of the list.
  pub(in crate::xrfdb) fn into_bytes(self) -> XrfResult<Vec<u8>> {
    let count: u32 = u32::narrow(self.block_count, "archive block count")?;

    Ok([&count.to_le_bytes()[..], &self.blocks, &self.rows].concat())
  }
}

use xrf_error::{XrfError, XrfResult};

use crate::volume::ArchiveFileDescriptor;

/// The sizes a volume's LZ4 blocks are stored at, in the order its entries were written. An entry takes a run of them
/// from its [`ArchiveFileDescriptor::first_block`]. Empty for a `.db` volume.
///
/// An entry is cut at the block size of its volume, the last block being what is left. A block stored at its unpacked
/// size is stored raw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArchiveBlockTable {
  block_size: u32,
  sizes: Vec<u32>,
}

impl ArchiveBlockTable {
  /// The most bytes one byte of an LZ4 block can stand for, which bounds what a stored size may claim to unpack to.
  pub(crate) const LZ4_EXPANSION_MAX: u64 = 255;

  pub(crate) fn new(block_size: u32, sizes: Vec<u32>) -> Self {
    Self { block_size, sizes }
  }

  /// Unpacked bytes every block but an entry's last holds.
  pub(crate) fn get_block_size(&self) -> u32 {
    self.block_size
  }

  /// The stored sizes of an LZ4 entry's blocks.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the table does not hold every block the entry's unpacked size asks for.
  pub(crate) fn get_sizes_of(&self, entry: &ArchiveFileDescriptor) -> XrfResult<&[u32]> {
    let first: usize = entry.first_block as usize;

    (self.block_size != 0)
      .then(|| entry.size_real.div_ceil(u64::from(self.block_size)))
      .and_then(|count| usize::try_from(count).ok())
      .and_then(|count| self.sizes.get(first..first.checked_add(count)?))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "entry '{}' of {} bytes takes blocks from {first} on, and its volume lists {} of {} bytes",
          entry.name,
          entry.size_real,
          self.sizes.len(),
          self.block_size
        ))
      })
  }

  /// Checks an LZ4 entry against its blocks: the table holds them all, none is stored larger than it unpacks to or
  /// claims more than it could hold, and together they are the entry's stored size.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the entry and what disagrees.
  pub(crate) fn ensure_describes(&self, entry: &ArchiveFileDescriptor) -> XrfResult {
    let mut left: u64 = entry.size_real;
    let mut stored: u64 = 0;

    for size in self.get_sizes_of(entry)?.iter().copied().map(u64::from) {
      let size_real: u64 = left.min(u64::from(self.block_size));

      if size > size_real || size_real > size * Self::LZ4_EXPANSION_MAX {
        return Err(XrfError::invalid(format!(
          "entry '{}' stores a block of {size_real} bytes in {size}",
          entry.name
        )));
      }

      left -= size_real;
      // In range: a block is a `u32` of bytes, and a volume lists fewer than 2^32 of them.
      stored += size;
    }

    if stored != entry.size_compressed {
      return Err(XrfError::invalid(format!(
        "entry '{}' is stored in {} bytes, and its blocks take {stored}",
        entry.name, entry.size_compressed
      )));
    }

    Ok(())
  }
}

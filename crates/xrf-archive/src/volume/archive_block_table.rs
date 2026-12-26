use xrf_error::{XrfError, XrfResult};

use crate::volume::ArchiveFileDescriptor;

/// Stored sizes of a volume's LZ4 blocks, in the order its entries were written. Empty for a `.db` volume.
///
/// An entry's blocks follow each other from [`ArchiveFileDescriptor::first_block`], each of the volume's block size but
/// the last, which holds the rest. A block stored at its unpacked size is raw.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArchiveBlockTable {
  block_size: u32,
  sizes: Vec<u32>,
}

impl ArchiveBlockTable {
  /// Most bytes one stored byte of an LZ4 block can unpack to, which limits the unpacked size a block may declare.
  pub(crate) const LZ4_EXPANSION_MAX: u64 = 255;

  pub(crate) fn new(block_size: u32, sizes: Vec<u32>) -> Self {
    Self { block_size, sizes }
  }

  /// Returns the unpacked bytes of every block but an entry's last.
  pub(crate) fn get_block_size(&self) -> u32 {
    self.block_size
  }

  /// Returns the stored sizes of an LZ4 entry's blocks.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the table does not hold every block of the entry.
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

  /// Checks an LZ4 entry against its blocks.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a block is missing, is stored larger than it unpacks to, declares more than LZ4 can
  /// expand to, or the blocks do not add up to the entry's stored size.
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
      // In range: a block size is a `u32`, and a volume lists fewer than 2^32 blocks.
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

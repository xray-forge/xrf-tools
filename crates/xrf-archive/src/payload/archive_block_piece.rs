use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, read_exact_at};
use xrf_lz4::Lz4Decoder;

use crate::volume::{ArchiveBlockTable, ArchiveFileDescriptor};

/// The part of one LZ4 entry's block that a read wants, and where it goes. It needs nothing of the pieces beside it, so
/// any worker reads any of them.
pub(super) struct ArchiveBlockPiece<'t> {
  /// Where the block lies in the volume.
  offset: u64,
  size_compressed: usize,
  size_real: usize,
  /// Unpacked bytes of the block before the wanted ones.
  skipped: usize,
  target: &'t mut [u8],
}

impl<'t> ArchiveBlockPiece<'t> {
  /// Cuts a read of `entry` from `start` into `target` at its blocks, in their order. The range must lie in the entry.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the volume does not list the entry's blocks.
  pub(super) fn split(
    blocks: &ArchiveBlockTable,
    entry: &ArchiveFileDescriptor,
    start: u64,
    target: &'t mut [u8],
  ) -> XrfResult<Vec<Self>> {
    let block_size: u64 = u64::from(blocks.get_block_size());
    let mut pieces: Vec<Self> = Vec::new();
    let mut rest: &'t mut [u8] = target;
    // Where the block at hand starts, in the volume and in the entry.
    let mut offset: u64 = entry.offset;
    let mut block_start: u64 = 0;

    for size_compressed in blocks.get_sizes_of(entry)?.iter().copied() {
      if rest.is_empty() {
        break;
      }

      let size_real: u64 = block_size.min(entry.size_real - block_start);
      let block_end: u64 = block_start + size_real;

      if start < block_end {
        // In a `usize`: both are at most a block, whose size is a `u32`.
        let skipped: usize = start.saturating_sub(block_start) as usize;
        let wanted: usize = rest.len().min(size_real as usize - skipped);
        let (piece, after): (&'t mut [u8], &'t mut [u8]) = rest.split_at_mut(wanted);

        pieces.push(Self {
          offset,
          size_compressed: size_compressed as usize,
          size_real: size_real as usize,
          skipped,
          target: piece,
        });
        rest = after;
      }

      offset += u64::from(size_compressed);
      block_start = block_end;
    }

    Ok(pieces)
  }

  /// Reads the block and leaves the wanted part of it in the target. `scratch` is for the caller to keep between
  /// pieces.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the block does not decompress to its size, and an IO error when it cannot be read.
  pub(super) fn read(self, file: &File, scratch: &mut Vec<u8>) -> XrfResult {
    // Stored at its own size, a block is raw.
    if self.size_compressed == self.size_real {
      read_exact_at(file, self.target, self.offset + self.skipped as u64)?;

      return Ok(());
    }

    let is_whole: bool = self.target.len() == self.size_real;
    // The stored block, then room for the unpacked one where only a part of it is wanted.
    let needed: usize = self.size_compressed + if is_whole { 0 } else { self.size_real };

    if scratch.len() < needed {
      scratch.resize(needed, 0);
    }

    let (stored, unpacked): (&mut [u8], &mut [u8]) = scratch[..needed].split_at_mut(self.size_compressed);

    read_exact_at(file, stored, self.offset)?;

    if is_whole {
      Self::decompress(stored, self.target)
    } else {
      Self::decompress(stored, unpacked)?;
      self
        .target
        .copy_from_slice(&unpacked[self.skipped..self.skipped + self.target.len()]);

      Ok(())
    }
  }

  /// Decompresses a block that must fill `target`.
  fn decompress(stored: &[u8], target: &mut [u8]) -> XrfResult {
    let written: usize = Lz4Decoder::decompress_into(stored, target)?;

    if written != target.len() {
      return Err(XrfError::invalid(format!(
        "a block decompressed to {written} bytes, and it holds {}",
        target.len()
      )));
    }

    Ok(())
  }
}

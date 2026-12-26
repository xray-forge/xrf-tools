use xrf_job::parallel::prelude::*;
use xrf_lz4::Lz4Encoder;

use crate::xrfdb::payload::XrfdbPayload;

/// Encodes payloads for an `.xrfdb` volume, as LZ4 blocks or raw.
///
/// Reuses the compressor's tables between entries, so keep one per worker. A payload never depends on earlier ones.
#[derive(Default)]
pub struct XrfdbEncoder {
  lz4: Lz4Encoder,
}

impl XrfdbEncoder {
  /// Unpacked bytes of a block. At this size 0.88 of the built gamedata's files are a single block.
  ///
  /// Larger blocks compress better, and smaller ones make range reads cheaper. In a sample of the built gamedata, 128
  /// KiB stored 1.006 times the bytes (1.025 times for meshes, 1.08 for spawns) and 512 KiB 0.997 times. All three
  /// decompress at the same speed.
  pub(crate) const BLOCK_SIZE: usize = 256 * 1024;

  /// A file must shrink by at least one part in this many to be stored compressed.
  ///
  /// At an eighth, reading the saved bytes takes as long as decompressing the file, for a drive reading 3 GB/s and
  /// eight workers decompressing 24 GB/s together. Sounds, videos, navigation graphs and small textures save less, and
  /// storing them raw makes the built gamedata 1.01 times as large.
  const SAVED_PART_MIN: usize = 8;

  /// Unpacked bytes [`Self::encode_parallel`] compresses between checks of whether compression pays.
  const PARALLEL_SIZE: usize = 64 * Self::BLOCK_SIZE;

  pub fn new() -> Self {
    Self::default()
  }

  /// Encodes `contents` as LZ4 blocks, or raw when those save less than an eighth.
  pub fn encode(&mut self, contents: Vec<u8>) -> XrfdbPayload {
    Self::encode_with(contents, Self::BLOCK_SIZE, |block| vec![self.lz4.compress(block)])
  }

  /// Encodes a large file on every worker of the current Rayon pool, with the same result as [`Self::encode`].
  ///
  /// The caller must not hold a lock another job of the pool may wait for, as in
  /// [`crate::ArchiveOpenVolumes::read_bytes_parallel`].
  pub fn encode_parallel(contents: Vec<u8>) -> XrfdbPayload {
    Self::encode_with(contents, Self::PARALLEL_SIZE, |blocks| {
      blocks
        .par_chunks(Self::BLOCK_SIZE)
        .map_init(Lz4Encoder::new, |lz4, block| lz4.compress(block))
        .collect()
    })
  }

  /// Encodes `contents` with `compress`, which gets `step` bytes at a time and returns their compressed blocks.
  fn encode_with(contents: Vec<u8>, step: usize, mut compress: impl FnMut(&[u8]) -> Vec<Vec<u8>>) -> XrfdbPayload {
    if contents.is_empty() {
      return XrfdbPayload::new_raw(contents);
    }

    let coded_max: usize = contents.len() - contents.len().div_ceil(Self::SAVED_PART_MIN);
    let mut coded: Vec<u8> = Vec::new();
    let mut blocks: Vec<usize> = Vec::with_capacity(contents.len().div_ceil(Self::BLOCK_SIZE));

    for part in contents.chunks(step) {
      for (block, compressed) in part.chunks(Self::BLOCK_SIZE).zip(compress(part)) {
        // Raw unless smaller, because a reader takes a block of its unpacked size as raw.
        let stored: &[u8] = if compressed.len() < block.len() {
          &compressed
        } else {
          block
        };

        blocks.push(stored.len());
        coded.extend_from_slice(stored);
      }

      if coded.len() > coded_max {
        return XrfdbPayload::new_raw(contents);
      }
    }

    XrfdbPayload::new_coded(contents, coded, blocks)
  }
}

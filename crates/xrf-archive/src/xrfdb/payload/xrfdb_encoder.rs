use xrf_job::parallel::prelude::*;
use xrf_lz4::Lz4Encoder;

use crate::xrfdb::payload::XrfdbPayload;

/// Encodes entries for an `.xrfdb` volume, as LZ4 blocks where that pays.
///
/// Keeps the compressor's tables between entries, so one per packing worker encodes any number of them. An entry's
/// payload never depends on the ones before it.
#[derive(Default)]
pub struct XrfdbEncoder {
  lz4: Lz4Encoder,
}

impl XrfdbEncoder {
  /// Unpacked bytes a block holds.
  ///
  /// Larger blocks find more to repeat, and smaller ones cost a range read less. Over a sample of every kind in the
  /// built gamedata 128 KiB leaves 1.006 times the bytes this does, 1.025 times for meshes and 1.08 for spawns, and
  /// 512 KiB 0.997 times. All three decompress at one speed, alone and on eight workers. At this size 0.88 of the files
  /// are one block.
  pub(crate) const BLOCK_SIZE: usize = 256 * 1024;

  /// A file must shrink by one part in this many to be stored compressed.
  ///
  /// Compressing pays where the bytes it saves take longer to read than the whole file does to decompress: an eighth,
  /// for a drive reading 3 GB/s and eight workers decompressing 24 GB/s together. What saves less is sound, video,
  /// navigation graphs and small textures, and keeping them raw leaves the built gamedata 1.01 times as large.
  const SAVED_PART_MIN: usize = 8;

  /// Unpacked bytes [`Self::encode_parallel`] compresses before it asks whether compressing pays.
  const PARALLEL_SIZE: usize = 64 * Self::BLOCK_SIZE;

  pub fn new() -> Self {
    Self::default()
  }

  /// `contents` as the volume will store them: in LZ4 blocks, or raw where those save less than an eighth.
  pub fn encode(&mut self, contents: Vec<u8>) -> XrfdbPayload {
    Self::encode_with(contents, Self::BLOCK_SIZE, |block| vec![self.lz4.compress(block)])
  }

  /// [`Self::encode`] with the blocks compressed on every worker of the Rayon pool the call runs on, for a file large
  /// enough to keep the rest of them waiting for one. The payload is the same.
  ///
  /// The caller must hold no lock another job of that pool may wait for, as for
  /// [`crate::ArchiveOpenVolumes::read_bytes_parallel`].
  pub fn encode_parallel(contents: Vec<u8>) -> XrfdbPayload {
    Self::encode_with(contents, Self::PARALLEL_SIZE, |blocks| {
      blocks
        .par_chunks(Self::BLOCK_SIZE)
        .map_init(Lz4Encoder::new, |lz4, block| lz4.compress(block))
        .collect()
    })
  }

  /// Encodes `contents` by `compress`, which is given `step` bytes at a time and returns their blocks compressed.
  fn encode_with(contents: Vec<u8>, step: usize, mut compress: impl FnMut(&[u8]) -> Vec<Vec<u8>>) -> XrfdbPayload {
    if contents.is_empty() {
      return XrfdbPayload::new_raw(contents);
    }

    let coded_max: usize = contents.len() - contents.len().div_ceil(Self::SAVED_PART_MIN);
    let mut coded: Vec<u8> = Vec::new();
    let mut blocks: Vec<usize> = Vec::with_capacity(contents.len().div_ceil(Self::BLOCK_SIZE));

    for part in contents.chunks(step) {
      for (block, compressed) in part.chunks(Self::BLOCK_SIZE).zip(compress(part)) {
        // Stored raw unless it is smaller: a reader takes a block of its unpacked size for a raw one.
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

use xrf_lzo::LzoEncoder;

/// Compresses entry payloads the way a volume stores them, LZO1X as xrCompress writes and the engine reads.
///
/// Keeps the compressor's working tables between entries, so one per worker compresses a whole volume without
/// allocating them again for each.
#[derive(Default)]
pub struct ArchiveCompressor {
  encoder: LzoEncoder,
}

impl ArchiveCompressor {
  pub fn new() -> Self {
    Self::default()
  }

  /// `contents` compressed, longer than they are where nothing in them repeats.
  ///
  /// # Panics
  ///
  /// Panics on 4 GiB or more, which no entry can describe.
  pub fn compress(&mut self, contents: &[u8]) -> Vec<u8> {
    self.encoder.compress(contents)
  }
}

#[cfg(test)]
mod tests {
  use xrf_lzo::LzoDecoder;

  use super::ArchiveCompressor;

  #[test]
  fn compresses_each_entry_so_the_reader_restores_it() {
    let mut compressor: ArchiveCompressor = ArchiveCompressor::new();
    let entries: [&[u8]; 2] = [&b"[section]\nkey = value\n".repeat(64), b"short"];

    // One compressor across entries, as a packing worker uses it, so what it keeps never leaks between them.
    for contents in entries {
      let compressed: Vec<u8> = compressor.compress(contents);
      let mut restored: Vec<u8> = vec![0; contents.len()];
      let written: usize = LzoDecoder::decompress_into(&compressed, &mut restored).unwrap();

      assert_eq!(&restored[..written], contents);
    }
  }
}

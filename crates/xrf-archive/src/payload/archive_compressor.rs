use xrf_lzo::LzoEncoder;

/// Compresses payloads for a `.db` volume with LZO1X, as xrCompress does.
///
/// Reuses its working tables between entries, so keep one per worker.
#[derive(Default)]
pub struct ArchiveCompressor {
  encoder: LzoEncoder,
}

impl ArchiveCompressor {
  pub fn new() -> Self {
    Self::default()
  }

  /// Compresses `contents`. The result is longer than the input when nothing in it repeats.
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

    // One compressor for every entry, so state kept between them would show.
    for contents in entries {
      let compressed: Vec<u8> = compressor.compress(contents);
      let mut restored: Vec<u8> = vec![0; contents.len()];
      let written: usize = LzoDecoder::decompress_into(&compressed, &mut restored).unwrap();

      assert_eq!(&restored[..written], contents);
    }
  }
}

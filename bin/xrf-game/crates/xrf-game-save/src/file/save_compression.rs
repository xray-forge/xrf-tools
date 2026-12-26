use std::io::{Read, Write};

use xrf_error::{XrfError, XrfResult};
use zstd::stream::{Decoder, Encoder};

/// Compression of a save's body, as a zstd level.
///
/// A higher level makes a smaller file and takes longer to write. Reading takes about as long at any level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveCompression {
  pub level: i32,
}

impl SaveCompression {
  /// Default level of zstd.
  pub const DEFAULT: Self = Self { level: 3 };

  /// Compresses `raw` into one zstd frame with its size and checksum.
  ///
  /// # Errors
  ///
  /// Returns an error when zstd refuses the level or the frame cannot be written.
  pub fn compress(self, raw: &[u8]) -> XrfResult<Vec<u8>> {
    let mut encoder: Encoder<'static, Vec<u8>> = Encoder::new(Vec::new(), self.level)?;

    encoder.include_checksum(true)?;
    encoder.include_contentsize(true)?;
    encoder.set_pledged_src_size(Some(raw.len() as u64))?;
    encoder.write_all(raw)?;

    Ok(encoder.finish()?)
  }

  /// Decompresses a body of `raw_length` bytes. The buffer grows while reading, so a false length allocates nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when the frame is damaged, its checksum fails, or its length is not `raw_length`.
  pub fn decompress(compressed: &[u8], raw_length: u64) -> XrfResult<Vec<u8>> {
    let decoder: Decoder<'_, &[u8]> = Decoder::with_buffer(compressed)?;
    let mut raw: Vec<u8> = Vec::new();

    decoder.take(raw_length.saturating_add(1)).read_to_end(&mut raw)?;

    if raw.len() as u64 != raw_length {
      return Err(XrfError::invalid(format!(
        "The save's body holds {} bytes where its file declares {raw_length}",
        raw.len()
      )));
    }

    Ok(raw)
  }
}

impl Default for SaveCompression {
  fn default() -> Self {
    Self::DEFAULT
  }
}

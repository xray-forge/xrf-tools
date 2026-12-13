use std::io::{Read, Write};

use xrf_error::{XrfError, XrfResult};
use zstd::stream::{Decoder, Encoder};

/// How hard a save's body is compressed: a zstd level. A higher level makes a smaller file and takes longer, on the
/// save thread, never the loop's; decompressing takes about as long at any level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveCompression {
  pub level: i32,
}

impl SaveCompression {
  /// zstd's own default, until measured saves choose another.
  pub const DEFAULT: Self = Self { level: 3 };

  /// Compresses `raw` as one zstd frame carrying its size and checksum.
  ///
  /// # Errors
  ///
  /// When zstd refuses the level or the frame does not write.
  pub fn compress(self, raw: &[u8]) -> XrfResult<Vec<u8>> {
    let mut encoder: Encoder<'static, Vec<u8>> = Encoder::new(Vec::new(), self.level)?;

    encoder.include_checksum(true)?;
    encoder.include_contentsize(true)?;
    encoder.set_pledged_src_size(Some(raw.len() as u64))?;
    encoder.write_all(raw)?;

    Ok(encoder.finish()?)
  }

  /// Decompresses a body of `raw_length` bytes, growing as it reads rather than sized by the length a file declares.
  ///
  /// # Errors
  ///
  /// When the frame is damaged, its checksum fails, or it holds another length than `raw_length`.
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

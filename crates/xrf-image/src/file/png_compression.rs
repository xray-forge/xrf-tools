use png::Compression;

/// Compression level of a PNG; every level is lossless.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PngCompression {
  /// Fast to write, for a file of about 1.3 times the size [`Self::Balanced`] gives.
  #[default]
  Fast,
  /// Smaller, for a file that is kept.
  Balanced,
}

impl From<PngCompression> for Compression {
  fn from(value: PngCompression) -> Self {
    match value {
      PngCompression::Fast => Self::Fast,
      PngCompression::Balanced => Self::Balanced,
    }
  }
}

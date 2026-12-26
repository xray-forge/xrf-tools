/// A line-terminated string and the terminator bytes that closed it, read by [`crate::ChunkReader::read_w1251_line`].
///
/// Files disagree on the terminator: `\r\n` is usual, some store a bare `\n`, and the engine accepts either. Pass both
/// fields to [`crate::ChunkWriter::write_w1251_line`] to write the same bytes back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkLine {
  pub value: String,
  /// The `\r` and `\n` bytes that ended the value, never empty: an unterminated read is an error.
  pub terminator: String,
}

impl ChunkLine {
  /// Returns whether a byte ends a line, as `is_term` decides (`xrCore/FS.cpp`).
  pub(crate) fn is_terminator(byte: u8) -> bool {
    byte == b'\r' || byte == b'\n'
  }
}

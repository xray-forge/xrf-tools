/// Outcome of the round trip of one OMF file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OmfRepackOutcome {
  Identical,
  /// File that parsed but serialized into different bytes.
  Mismatched,
  /// File that was read but is not an OMF file the reader accepts, which is judged content like a mismatch.
  Malformed,
  /// File that could not be read, which is the run's failure rather than a verdict.
  Failed,
}

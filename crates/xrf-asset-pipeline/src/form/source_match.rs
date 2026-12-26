/// Result of comparing a file packed from its sources with the original.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SourceMatch {
  /// Byte for byte the same.
  Identical,
  /// Other bytes that the game reads the same.
  Equivalent {
    /// Whether the original is a model drawn with fewer faces at a distance and the packed one is drawn whole.
    is_drawn_whole: bool,
  },
  /// Description of the difference.
  Different(String),
}

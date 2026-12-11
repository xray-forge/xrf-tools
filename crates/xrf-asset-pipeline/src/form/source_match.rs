/// How a file packed from its sources stands in the game for the one they were unpacked from.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SourceMatch {
  /// Byte for byte the same.
  Identical,
  /// Other bytes, of which the game reads the same.
  Equivalent {
    /// Whether the original is a model shedding faces at a distance where the packed one draws every one.
    is_drawn_whole: bool,
  },
  /// What keeps it from standing for the original.
  Different(String),
}

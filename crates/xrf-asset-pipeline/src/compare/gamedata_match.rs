use crate::compare::gamedata_difference::GamedataDifference;

/// Result of comparing one file with the reference's.
pub(crate) enum GamedataMatch {
  /// Byte for byte the same.
  Identical,
  /// Other bytes that do the same in the game.
  Equivalent {
    /// Whether it is a model that the reference draws with fewer faces at a distance and this gamedata draws whole.
    is_drawn_whole: bool,
  },
  Different(GamedataDifference),
}

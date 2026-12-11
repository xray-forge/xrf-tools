use crate::compare::gamedata_difference::GamedataDifference;

/// How one file of a gamedata stands to the reference's.
pub(crate) enum GamedataMatch {
  /// Byte for byte the same.
  Identical,
  /// Of other bytes that do the same in the game.
  Equivalent {
    /// Whether it is a model the reference sheds faces of at a distance where this one draws every one.
    is_drawn_whole: bool,
  },
  Different(GamedataDifference),
}

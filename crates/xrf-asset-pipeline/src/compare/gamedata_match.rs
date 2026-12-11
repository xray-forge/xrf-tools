use crate::compare::gamedata_difference::GamedataDifference;

/// How one file of a gamedata stands to the reference's.
pub(crate) enum GamedataMatch {
  /// Byte for byte the same.
  Identical,
  /// A model of other bytes, of which the engine reads the same.
  Equivalent {
    /// Whether the reference sheds faces at a distance where this one draws every one.
    is_drawn_whole: bool,
  },
  Different(GamedataDifference),
}

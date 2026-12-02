/// What a pick does with glass and the other translucent surfaces.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PickGlass {
  /// Glass is the nearest surface a click meets.
  Meets,
  /// The pick passes glass by, to what stands behind it.
  PassesBy,
}

impl PickGlass {
  /// A pick's way with glass where it passes it by (`is_through`) or not.
  pub(crate) fn of(is_through: bool) -> Self {
    if is_through { Self::PassesBy } else { Self::Meets }
  }
}

/// Treatment of glass and other translucent surfaces by a pick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PickGlass {
  /// Glass can be picked.
  Meets,
  /// The pick goes through glass to the surface behind it.
  PassesBy,
}

impl PickGlass {
  /// Returns `PassesBy` when `is_through`, otherwise `Meets`.
  pub(crate) fn of(is_through: bool) -> Self {
    if is_through { Self::PassesBy } else { Self::Meets }
  }
}

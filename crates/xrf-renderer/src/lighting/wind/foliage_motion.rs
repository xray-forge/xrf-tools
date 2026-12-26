/// Motion of the foliage this frame, for the trees' flow fields and the grass's sway: blown by the wind, or held still.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FoliageMotion {
  Blowing,
  Still,
}

impl FoliageMotion {
  /// Returns `Blowing` when `is_windy`, else `Still`.
  pub(crate) fn of(is_windy: bool) -> Self {
    if is_windy { Self::Blowing } else { Self::Still }
  }
}

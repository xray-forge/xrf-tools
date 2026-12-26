/// Output of the bitmask's search and accumulation: the occlusion alone, or the light beside it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VbaoGathering {
  Occlusion,
  Light,
}

impl VbaoGathering {
  /// Returns the gathering with the light when `is_lit`, else the occlusion alone.
  pub(crate) fn of(is_lit: bool) -> Self {
    if is_lit { Self::Light } else { Self::Occlusion }
  }
}

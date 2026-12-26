/// State a campfire is in or turns to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CampfireState {
  Lit,
  Out,
}

impl CampfireState {
  /// Returns `Lit` when `is_lit` is set, else `Out`.
  pub(crate) fn of(is_lit: bool) -> Self {
    if is_lit { Self::Lit } else { Self::Out }
  }
}

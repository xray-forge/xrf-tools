/// Whether thunder may strike this frame, or is held off by the view's toggle or unlit mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ThunderPlay {
  Striking,
  Held,
}

impl ThunderPlay {
  /// Returns the striking state when `is_thundering` is set, else the held one.
  pub(crate) fn of(is_thundering: bool) -> Self {
    if is_thundering { Self::Striking } else { Self::Held }
  }
}

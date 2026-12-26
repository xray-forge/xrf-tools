use crate::input::overlay_hold::OverlayHold;

/// Outcome of one platform event given to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayTaken {
  /// Left to the game, because nothing holds input or the host does not read the event.
  Passed,
  /// Kept from the game for the overlay.
  Kept,
  /// Escape, kept from the game, requesting the front hold to close; its owner closes it.
  CloseAsked(OverlayHold),
}

impl OverlayTaken {
  /// Returns whether the event was kept from the game.
  pub fn is_kept(self) -> bool {
    self != Self::Passed
  }
}

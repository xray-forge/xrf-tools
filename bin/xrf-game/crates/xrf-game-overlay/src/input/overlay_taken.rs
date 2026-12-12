use crate::input::overlay_hold::OverlayHold;

/// What the host did with one platform event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayTaken {
  /// Left to the game: nothing holds input, or it is an event the host never reads.
  Passed,
  /// Kept from the game for the overlay.
  Kept,
  /// Escape, kept from the game, asking the hold in front closed; its owner closes it.
  CloseAsked(OverlayHold),
}

impl OverlayTaken {
  /// Returns whether the event was kept from the game.
  pub fn is_kept(self) -> bool {
    self != Self::Passed
  }
}

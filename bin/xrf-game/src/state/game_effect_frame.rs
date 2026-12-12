use std::time::Duration;

/// One lasting effect on the player as the HUD lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameEffectFrame {
  /// The definition's key: the item's section, with the booster after a colon.
  pub key: String,
  /// The real time it has left; `None` until its source takes it off.
  pub remaining: Option<Duration>,
  pub stacks: u16,
}

use std::time::Duration;

/// Lasting effect on the player as the HUD lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameEffectModel {
  /// Key of the definition: the item's section and the booster, separated by a colon.
  pub key: String,
  /// Real time left; `None` for an effect that lasts until its source removes it.
  pub remaining: Option<Duration>,
  pub stacks: u16,
}

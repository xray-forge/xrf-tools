/// Lasting effect on the player as the HUD lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameEffectModel {
  /// Name of the definition.
  pub key: String,
  /// Seconds of play left, whole and rounded up, at the present time factor; `None` for an effect that lasts until it
  /// is removed.
  pub remaining: Option<u64>,
  pub stacks: u16,
}

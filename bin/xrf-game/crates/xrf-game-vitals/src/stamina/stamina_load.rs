use xrf_game_objects::Archived;

use crate::stamina::worn_power_loss::WornPowerLoss;

/// What a creature carries and wears, as its inventory tells it each tick: the carried weight in kilograms, the carry
/// limit (`CActor::MaxCarryWeight`), the weight the outfit, backpack and belt artefacts add to both limits
/// (`get_additional_weight`), and the worn items' power loss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Archived)]
pub struct StaminaLoad {
  pub carried: f32,
  pub max_carry: f32,
  pub extra: f32,
  pub worn: WornPowerLoss,
}

impl StaminaLoad {
  /// Returns the carried share of the carry limit, past 1 when overloaded; 0 with no limit.
  pub fn get_share(&self) -> f32 {
    if self.max_carry > 0.0 {
      self.carried / self.max_carry
    } else {
      0.0
    }
  }
}

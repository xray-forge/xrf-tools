use xrf_game_serialization::StateSerialize;

use crate::stamina::worn_power_loss::WornPowerLoss;

/// Weight and equipment of a creature in a tick. Weights are in kilograms.
///
/// The extra weight of the outfit, backpack and belt artefacts (`get_additional_weight`) adds to the carry limit
/// (`CActor::MaxCarryWeight`) and to the walk limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct StaminaLoad {
  pub carried: f32,
  pub max_carry: f32,
  pub extra: f32,
  pub worn: WornPowerLoss,
}

impl StaminaLoad {
  /// Returns the carried share of the carry limit, above 1 past the limit, or 0 without a limit.
  pub fn get_share(&self) -> f32 {
    if self.max_carry > 0.0 {
      self.carried / self.max_carry
    } else {
      0.0
    }
  }
}

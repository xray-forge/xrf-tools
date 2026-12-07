use xrf_game_objects::{StateDigest, StateHasher};

use crate::stamina::worn_power_loss::WornPowerLoss;

/// What a creature carries and wears, as its inventory tells it each tick: the carried weight in kilograms, the carry
/// limit (`CActor::MaxCarryWeight`), the weight the outfit, backpack and belt artefacts add to both limits
/// (`get_additional_weight`), and the worn items' power loss.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaminaLoad {
  pub carried: f32,
  pub max_carry: f32,
  pub extra: f32,
  pub worn: WornPowerLoss,
}

impl StateDigest for StaminaLoad {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      carried,
      max_carry,
      extra,
      worn,
    } = self;

    carried.digest(hasher);
    max_carry.digest(hasher);
    extra.digest(hasher);
    worn.digest(hasher);
  }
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

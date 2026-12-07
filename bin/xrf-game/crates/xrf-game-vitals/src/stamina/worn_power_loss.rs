use xrf_game_objects::{StateDigest, StateHasher};

/// The `power_loss` of what a creature wears in its outfit, helmet and backpack slots, each `None` for an empty slot,
/// which `CEntityCondition::HitPowerEffect` turns into the share of a walk's or a jump's cost it takes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WornPowerLoss {
  pub outfit: Option<f32>,
  pub helmet: Option<f32>,
  pub backpack: Option<f32>,
}

impl StateDigest for WornPowerLoss {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      outfit,
      helmet,
      backpack,
    } = self;

    outfit.digest(hasher);
    helmet.digest(hasher);
    backpack.digest(hasher);
  }
}

impl WornPowerLoss {
  /// What an empty slot counts for (`EPS`).
  const EMPTY: f32 = 0.000_1;

  /// Share of the three items' mean taken (`f_power_loss_factor`).
  const FACTOR: f32 = 0.5;

  /// Share taken whatever is worn (`f_power_loss_bias`).
  const BIAS: f32 = 0.25;

  /// Returns the share of a cost taken (`HitPowerEffect`): the three items' mean `power_loss`, an empty slot counting
  /// almost none, by the factor, plus the bias, held to 0 to 1. Nothing worn takes about a quarter, heavy armour more.
  pub fn get_factor(&self) -> f32 {
    let Self {
      outfit,
      helmet,
      backpack,
    } = *self;
    let sum: f32 = [outfit, helmet, backpack]
      .into_iter()
      .map(|loss| loss.unwrap_or(Self::EMPTY))
      .sum::<f32>();

    (sum / 3.0 * Self::FACTOR + Self::BIAS).clamp(0.0, 1.0)
  }
}

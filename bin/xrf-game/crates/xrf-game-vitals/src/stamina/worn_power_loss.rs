use xrf_game_serialization::StateSerialize;

/// `power_loss` of the items in a creature's outfit, helmet and backpack slots, `None` for an empty slot. X-Ray's
/// `CEntityCondition::HitPowerEffect` turns them into a factor on the cost of a walk or a jump.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WornPowerLoss {
  pub outfit: Option<f32>,
  pub helmet: Option<f32>,
  pub backpack: Option<f32>,
}

impl WornPowerLoss {
  /// Value of an empty slot (`EPS`).
  const EMPTY: f32 = 0.000_1;

  /// Factor on the mean of the three items (`f_power_loss_factor`).
  const FACTOR: f32 = 0.5;

  /// Share of a cost that applies with nothing worn (`f_power_loss_bias`).
  const BIAS: f32 = 0.25;

  /// Returns the factor on a cost, from 0 to 1 (`HitPowerEffect`): the mean `power_loss` of the three slots times
  /// `Self::FACTOR`, plus `Self::BIAS`.
  ///
  /// It is about 0.25 with nothing worn, and higher in heavy armour.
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

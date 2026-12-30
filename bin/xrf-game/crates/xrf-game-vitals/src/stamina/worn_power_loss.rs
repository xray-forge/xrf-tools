use xrf_game_serialization::StateSerialize;

/// `power_loss` of the gear that a creature wears, added up. X-Ray's `CEntityCondition::HitPowerEffect` turns that of
/// the outfit, the helmet and the backpack into a factor on the cost of a walk or a jump.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WornPowerLoss {
  /// Sum over the worn items that have a loss.
  total: f32,
  /// Number of those items.
  count: u32,
}

impl WornPowerLoss {
  /// Number of items that the factor takes the mean over, whatever is worn.
  const COUNTED: u32 = 3;

  /// Loss of each item short of `Self::COUNTED` (`EPS`).
  const EMPTY: f32 = 0.000_1;

  /// Factor on that mean (`f_power_loss_factor`).
  const FACTOR: f32 = 0.5;

  /// Share of a cost that applies with nothing worn (`f_power_loss_bias`).
  const BIAS: f32 = 0.25;

  /// Adds up the `losses` of worn items.
  pub fn of(losses: impl IntoIterator<Item = f32>) -> Self {
    losses.into_iter().fold(Self::default(), |worn, loss| Self {
      total: worn.total + loss,
      count: worn.count + 1,
    })
  }

  /// Returns the factor on a cost, from 0 to 1 (`HitPowerEffect`): the loss of the gear over `Self::COUNTED`, times
  /// `Self::FACTOR`, plus `Self::BIAS`.
  ///
  /// It is about 0.25 with nothing worn, and higher in heavy armour.
  pub fn get_factor(&self) -> f32 {
    let missing: u32 = Self::COUNTED.saturating_sub(self.count);
    let sum: f32 = (0..missing).fold(self.total, |sum, _| sum + Self::EMPTY);

    (sum / Self::COUNTED as f32 * Self::FACTOR + Self::BIAS).clamp(0.0, 1.0)
  }
}

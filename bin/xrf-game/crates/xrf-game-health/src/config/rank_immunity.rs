use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Factors on the hits a stalker takes by its rank, from `[ranks_properties]` (`CAI_Stalker::net_Spawn`). The factor
/// changes from the novice's at rank 0 to the experienced one at rank 100.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RankImmunity {
  /// Factor at rank 0 (`immunities_novice_k`).
  pub novice: f32,
  /// Factor at rank 100 (`immunities_experienced_k`).
  pub experienced: f32,
}

impl Default for RankImmunity {
  /// Creates factors that take hits in full at every rank.
  fn default() -> Self {
    Self {
      novice: 1.0,
      experienced: 1.0,
    }
  }
}

impl RankImmunity {
  /// Section with the factors.
  pub const SECTION: &'static str = "ranks_properties";

  /// Reads `[ranks_properties]`, where both keys are required.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();

    Self {
      novice: section.require_or("immunities_novice_k", fallback.novice),
      experienced: section.require_or("immunities_experienced_k", fallback.experienced),
    }
  }

  /// Returns the factor of `rank`, limited to the range 0 to 100. A rank that was never set counts as 0.
  pub fn get(&self, rank: Option<i32>) -> f32 {
    // X-Ray limits the whole rank before it divides, with `clamp(rank, 0, 100)`.
    let share: f32 = f32::from(u8::try_from(rank.unwrap_or(0).clamp(0, 100)).unwrap_or(0)) / 100.0;

    self.novice + (self.experienced - self.novice) * share
  }
}

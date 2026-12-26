use serde::Serialize;
use xrf_game_config::ConfigReader;

/// The factor a stalker takes hits by for its rank, `[ranks_properties]` as `CAI_Stalker::reload` weighs it: from the
/// novice's at rank 0 to the experienced's at rank 100.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RankImmunity {
  /// `immunities_novice_k`.
  pub novice: f32,
  /// `immunities_experienced_k`.
  pub experienced: f32,
}

impl Default for RankImmunity {
  /// Every rank taking hits whole.
  fn default() -> Self {
    Self {
      novice: 1.0,
      experienced: 1.0,
    }
  }
}

impl RankImmunity {
  /// The section holding the factors.
  pub const SECTION: &'static str = "ranks_properties";

  /// Reads `[ranks_properties]`, both keys required.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();

    Self {
      novice: section.require_or("immunities_novice_k", fallback.novice),
      experienced: section.require_or("immunities_experienced_k", fallback.experienced),
    }
  }

  /// Returns the factor of `rank`, held to 0 to 100; a rank never set counts as 0.
  pub fn get(&self, rank: Option<i32>) -> f32 {
    // Held in whole ranks before the division, as `clamp(rank, 0, 100)` is.
    let share: f32 = f32::from(u8::try_from(rank.unwrap_or(0).clamp(0, 100)).unwrap_or(0)) / 100.0;

    self.novice + (self.experienced - self.novice) * share
  }
}

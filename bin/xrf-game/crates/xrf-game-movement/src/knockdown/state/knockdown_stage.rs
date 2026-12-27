use xrf_game_serialization::StateSerialize;

use crate::knockdown::state::knockdown_fall::KnockdownFall;
use crate::knockdown::state::knockdown_rise::KnockdownRise;

/// Stage of a knocked down body.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub enum KnockdownStage {
  /// Limp fall through the physics world.
  #[state(tag = 0)]
  Falling(KnockdownFall),
  /// Rest since tick `since`: for good when dead, until the rise when living.
  #[state(tag = 1)]
  Lying { since: u64 },
  /// Rise at the place of its record.
  #[state(tag = 2)]
  Rising(KnockdownRise),
}

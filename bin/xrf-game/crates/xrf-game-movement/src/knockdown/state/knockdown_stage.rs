use xrf_game_archive::Archived;

use crate::knockdown::state::knockdown_fall::KnockdownFall;
use crate::knockdown::state::knockdown_rise::KnockdownRise;

/// What a body knocked down does.
#[derive(Clone, Debug, PartialEq, Archived)]
pub enum KnockdownStage {
  /// Falls limp through the physics world.
  #[archived(tag = 0)]
  Falling(KnockdownFall),
  /// Lies where it came to rest at tick `since`: the dead for good, the living until they get up.
  #[archived(tag = 1)]
  Lying { since: u64 },
  /// Gets up where its record stands it.
  #[archived(tag = 2)]
  Rising(KnockdownRise),
}

use std::sync::Arc;

use crate::gait::creature_gaits::CreatureGaits;
use crate::motion::creature_death_motions::CreatureDeathMotions;

/// What creatures' motions read and no step writes, from the creature sections as a game starts: the speeds each
/// walking section's cycles are chosen by, and the death motions each draws from.
#[derive(Clone, Debug, Default)]
pub struct AnimationConfig {
  pub gaits: Arc<CreatureGaits>,
  pub deaths: Arc<CreatureDeathMotions>,
}

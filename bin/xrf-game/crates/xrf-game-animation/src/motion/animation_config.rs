use std::sync::Arc;

use serde::Serialize;

use crate::gait::creature_gaits::CreatureGaits;
use crate::motion::creature_death_motions::CreatureDeathMotions;

/// Gaits and death motions of the creature sections, read at a game's start and never written by a step.
#[derive(Clone, Debug, Default, Serialize)]
pub struct AnimationConfig {
  pub gaits: Arc<CreatureGaits>,
  pub deaths: Arc<CreatureDeathMotions>,
}

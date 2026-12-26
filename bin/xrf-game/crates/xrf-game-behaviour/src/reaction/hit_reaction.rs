use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_math::glam::Vec3;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// Reaction of a creature to a hit: for a moment it stops and turns to where its attacker stood.
///
/// It is computed from the hit the creature remembers, so it has no row, ends by itself and continues after a load.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitReaction {
  /// Position of the attacker at the hit.
  pub striker: Vec3,
}

impl HitReaction {
  /// Duration of the reaction, restarted by each hit.
  pub const DURATION: Duration = Duration::from_millis(500);

  /// Returns the reaction at the tick of `time` to the last hit in `memory`, or `None` when it holds none newer than
  /// [`Self::DURATION`].
  pub fn find(memory: &CreatureMemory, time: &LoopTime) -> Option<Self> {
    let hit: &Stimulus = memory.stimuli.iter().rfind(|stimulus| stimulus.sense == Sense::Hit)?;
    let age: u128 = u128::from(time.tick.saturating_sub(hit.tick)) * time.step.as_nanos();

    (age <= Self::DURATION.as_nanos()).then_some(Self { striker: hit.position })
  }
}

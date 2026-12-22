use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_math::glam::Vec3;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// How a creature takes a hit: it stops and turns to where its striker stood, for a moment. It is read from the hit the
/// creature remembers, so it keeps no row and ends by itself, through a save too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitReaction {
  /// Where the striker stood as it struck.
  pub striker: Vec3,
}

impl HitReaction {
  /// How long after a hit a creature reacts to it; each hit begins it anew.
  pub const DURATION: Duration = Duration::from_millis(500);

  /// Returns the reaction at the tick of `time` of a creature remembering `memory`, to the last hit it took; `None`
  /// once the hit is older than [`Self::DURATION`] or it remembers none.
  pub fn find(memory: &CreatureMemory, time: &LoopTime) -> Option<Self> {
    let hit: &Stimulus = memory.stimuli.iter().rfind(|stimulus| stimulus.sense == Sense::Hit)?;
    let age: u128 = u128::from(time.tick.saturating_sub(hit.tick)) * time.step.as_nanos();

    (age <= Self::DURATION.as_nanos()).then_some(Self { striker: hit.position })
  }
}

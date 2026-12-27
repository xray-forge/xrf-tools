use std::sync::Arc;

use xrf_game_loop::LoopTime;
use xrf_game_serialization::StateSerialize;

/// Hit power built up in a creature and its current stagger (`CCustomMonster::m_critical_wound_accumulator`).
///
/// Only a creature with a stagger definition that was hit has a row.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct Stagger {
  /// Power of the hits since the last stagger, less the recovery.
  pub(crate) worn: f32,
  /// Tick at which `worn` was last updated.
  pub(crate) worn_at: u64,
  /// Motion of the stagger, played until tick `until`.
  pub(crate) motion: Option<Arc<str>>,
  pub(crate) until: u64,
}

impl Stagger {
  /// Returns the stagger's motion at `tick`, or `None` when the creature is not staggering.
  pub fn find_motion(&self, tick: u64) -> Option<&Arc<str>> {
    self.motion.as_ref().filter(|_| tick < self.until)
  }

  /// Returns the hit power built up at `time`, after a `recovery` of that much power a second.
  pub fn find_worn(&self, time: &LoopTime, recovery: f32) -> f32 {
    let seconds: f32 = time.tick.saturating_sub(self.worn_at) as f32 * time.step.as_secs_f32();

    (self.worn - recovery * seconds).max(0.0)
  }
}

use std::sync::Arc;

use xrf_game_archive::Archived;
use xrf_game_loop::LoopTime;

/// How far hits wore a creature down and how it staggers, a row only one hits can stagger and struck lately has
/// (`CCustomMonster::m_critical_wound_accumulator`).
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct Stagger {
  /// Power of the hits it took since it last staggered, less what it got over.
  pub(crate) worn: f32,
  /// Tick `worn` was last counted on.
  pub(crate) worn_at: u64,
  /// The motion it staggers by until tick `until`.
  pub(crate) motion: Option<Arc<str>>,
  pub(crate) until: u64,
}

impl Stagger {
  /// Returns the motion it staggers by at `tick`; `None` for one that stands firm.
  pub fn find_motion(&self, tick: u64) -> Option<&Arc<str>> {
    self.motion.as_ref().filter(|_| tick < self.until)
  }

  /// Returns the power of the hits that wear it down at `time`, less the `recovery` it gets over a second.
  pub(crate) fn find_worn(&self, time: &LoopTime, recovery: f32) -> f32 {
    let seconds: f32 = time.tick.saturating_sub(self.worn_at) as f32 * time.step.as_secs_f32();

    (self.worn - recovery * seconds).max(0.0)
  }
}

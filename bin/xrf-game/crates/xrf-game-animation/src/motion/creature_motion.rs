use std::time::Duration;

use xrf_game_serialization::StateSerialize;

use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_cycle::CreatureCycle;

/// Cycle that a creature plays after a tick, with its start and rate. Presentation plays it, and a hit poses the
/// skeleton by it.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct CreatureMotion {
  #[state(required)]
  pub kind: CreatureKind,
  #[state(required)]
  pub cycle: CreatureCycle,
  /// Tick at which the cycle began. A new value plays it again from its start.
  pub started: u64,
  /// Factor on the motion's own speed.
  pub rate: f32,
  /// Played time at tick `rated`, in seconds at rate 1.
  pub phase: f32,
  /// Tick of the last rate change.
  pub rated: u64,
}

impl CreatureMotion {
  /// Creates a cycle that begins at `tick` with `rate`.
  pub fn begin(kind: CreatureKind, cycle: CreatureCycle, tick: u64, rate: f32) -> Self {
    Self {
      kind,
      cycle,
      started: tick,
      rate,
      phase: 0.0,
      rated: tick,
    }
  }

  /// Returns the motions of the cycle, one for each partition, with the fallback for a visual that lacks the motion.
  ///
  /// A cycle by speed has no fallback, and a death motion has that of its kind. A stagger is one motion for the whole
  /// body.
  pub fn get_motions(&self) -> Vec<(&str, Option<&'static str>)> {
    match &self.cycle {
      CreatureCycle::Death(motion) => vec![(motion, Some(self.kind.get_death_fallback()))],
      CreatureCycle::Stagger(motion) => vec![(motion, None)],
      cycle => self.kind.get_motions(cycle).iter().map(|name| (*name, None)).collect(),
    }
  }

  /// Returns the time the cycle has played at `tick`, in seconds at rate 1, with ticks of length `step`. A sampler
  /// multiplies it by the motion's own speed.
  ///
  /// The time counts from the last rate change in `f64`, so a long cycle keeps its precision.
  pub fn get_played(&self, tick: u64, step: Duration) -> f32 {
    let ticks: f64 = tick.saturating_sub(self.rated) as f64;

    (f64::from(self.phase) + ticks * step.as_secs_f64() * f64::from(self.rate)) as f32
  }

  /// Returns whether the cycle holds its pose.
  pub fn is_held(&self) -> bool {
    self.rate == 0.0
  }

  /// Sets the rate from `tick` on, and keeps the time already played.
  pub fn set_rate(&mut self, rate: f32, tick: u64, step: Duration) {
    if rate != self.rate {
      self.phase = self.get_played(tick, step);
      self.rated = tick;
      self.rate = rate;
    }
  }
}

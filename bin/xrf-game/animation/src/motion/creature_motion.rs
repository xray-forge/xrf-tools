use std::time::Duration;

use xrf_game_objects::{StateDigest, StateHasher};

use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_cycle::CreatureCycle;

/// The cycle a creature plays after a tick: which, since when and how fast. Presentation plays it, and a hit samples
/// the creature's skeleton where it stands at a tick.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureMotion {
  pub kind: CreatureKind,
  pub cycle: CreatureCycle,
  /// Tick the cycle began on; a new value plays it again from its start.
  pub started: u64,
  /// Times the motion's own speed.
  pub rate: f32,
  /// How far the cycle had played on tick `rated`, in seconds at rate 1.
  pub phase: f32,
  /// Tick the rate last changed on.
  pub rated: u64,
}

impl CreatureMotion {
  /// Returns a cycle begun on `tick` at `rate`.
  pub fn begin(kind: CreatureKind, cycle: CreatureCycle, (tick, rate): (u64, f32)) -> Self {
    Self {
      kind,
      cycle,
      started: tick,
      rate,
      phase: 0.0,
      rated: tick,
    }
  }

  /// Returns the motions it plays, each on its own partition, beside the motion played in place of one the visual
  /// lacks: a cycle by speed has none, a death motion its kind's fallback.
  pub fn get_motions(&self) -> Vec<(&str, Option<&'static str>)> {
    match &self.cycle {
      CreatureCycle::Death(motion) => vec![(motion, Some(self.kind.get_death_fallback()))],
      cycle => self.kind.get_motions(cycle).iter().map(|name| (*name, None)).collect(),
    }
  }

  /// Returns how far the cycle has played on `tick` with ticks `step` long, in seconds at rate 1, which a sampler times
  /// by the motion's own speed. Counted from the last change of rate in `f64`, so a long cycle keeps its precision.
  pub fn get_played(&self, (tick, step): (u64, Duration)) -> f32 {
    let ticks: f64 = tick.saturating_sub(self.rated) as f64;

    (f64::from(self.phase) + ticks * step.as_secs_f64() * f64::from(self.rate)) as f32
  }

  /// Sets the rate from `tick` on, keeping how far the cycle has played.
  pub fn set_rate(&mut self, rate: f32, (tick, step): (u64, Duration)) {
    if rate != self.rate {
      self.phase = self.get_played((tick, step));
      self.rated = tick;
      self.rate = rate;
    }
  }
}

impl StateDigest for CreatureMotion {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      kind,
      cycle,
      started,
      rate,
      phase,
      rated,
    } = self;

    kind.digest(hasher);
    cycle.digest(hasher);
    started.digest(hasher);
    rate.digest(hasher);
    phase.digest(hasher);
    rated.digest(hasher);
  }
}

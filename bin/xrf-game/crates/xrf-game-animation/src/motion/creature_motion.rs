use std::time::Duration;

use xrf_game_archive::Archived;

use crate::gait::creature_kind::CreatureKind;
use crate::motion::creature_cycle::CreatureCycle;

/// The cycle a creature plays after a tick: which, since when and how fast. Presentation plays it, and a hit samples
/// the creature's skeleton where it stands at a tick.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct CreatureMotion {
  #[archived(required)]
  pub kind: CreatureKind,
  #[archived(required)]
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

  /// Returns the motions it plays, each on its own partition, beside the motion played in place of one the visual
  /// lacks: a cycle by speed has none, a death motion its kind's fallback. A stagger moves the whole body alone.
  pub fn get_motions(&self) -> Vec<(&str, Option<&'static str>)> {
    match &self.cycle {
      CreatureCycle::Death(motion) => vec![(motion, Some(self.kind.get_death_fallback()))],
      CreatureCycle::Stagger(motion) => vec![(motion, None)],
      cycle => self.kind.get_motions(cycle).iter().map(|name| (*name, None)).collect(),
    }
  }

  /// Returns how far the cycle has played on `tick` with ticks `step` long, in seconds at rate 1, which a sampler times
  /// by the motion's own speed. Counted from the last change of rate in `f64`, so a long cycle keeps its precision.
  pub fn get_played(&self, tick: u64, step: Duration) -> f32 {
    let ticks: f64 = tick.saturating_sub(self.rated) as f64;

    (f64::from(self.phase) + ticks * step.as_secs_f64() * f64::from(self.rate)) as f32
  }

  /// Whether it holds the pose it is in.
  pub fn is_held(&self) -> bool {
    self.rate == 0.0
  }

  /// Sets the rate from `tick` on, keeping how far the cycle has played.
  pub fn set_rate(&mut self, rate: f32, tick: u64, step: Duration) {
    if rate != self.rate {
      self.phase = self.get_played(tick, step);
      self.rated = tick;
      self.rate = rate;
    }
  }
}

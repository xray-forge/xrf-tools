use std::hint::black_box;
use std::time::{Duration, Instant};

use xrf_game_loop::{LoopSpan, LoopSpans, LoopState};
use xrf_game_state::{GameCommand, GameState};

use crate::crowd_scene::CrowdScene;

/// Tick times, whole and per system, and the time of the frame built after each.
pub(crate) struct TickTimes {
  ticks: u32,
  whole: Duration,
  worst: Duration,
  /// Time of the frames, which no tick's time holds.
  frames: Duration,
  /// Time per system, in step order.
  systems: Vec<Duration>,
}

impl TickTimes {
  /// Smallest share of the tick a system is printed for.
  const LEAST_SHARE: f64 = 0.01;

  pub(crate) fn new() -> Self {
    Self {
      ticks: 0,
      whole: Duration::ZERO,
      worst: Duration::ZERO,
      frames: Duration::ZERO,
      systems: vec![Duration::ZERO; GameState::SYSTEMS.len()],
    }
  }

  /// Steps `scene` one tick with `commands`, builds its frame and returns the tick's time alone.
  pub(crate) fn time(&mut self, scene: &mut CrowdScene, commands: Vec<GameCommand>) -> Duration {
    let mut systems: Vec<Duration> = vec![Duration::ZERO; self.systems.len()];
    let began: Instant = Instant::now();

    scene.step_timed(commands, LoopSpans::timed(&mut systems));

    let taken: Duration = began.elapsed();
    let framing: Instant = Instant::now();

    black_box(scene.build_frame());
    self.frames += framing.elapsed();

    self.ticks += 1;
    self.whole += taken;
    self.worst = self.worst.max(taken);

    for (sum, taken) in self.systems.iter_mut().zip(systems) {
      *sum += taken;
    }

    taken
  }

  /// Prints the mean time of a tick, of a frame and of each system above the smallest share, the costliest first.
  pub(crate) fn tell(&self, name: &str) {
    if self.ticks == 0 {
      return;
    }

    let to_us = |time: Duration| time.as_secs_f64() * 1e6 / f64::from(self.ticks);
    let least: f64 = to_us(self.whole) * Self::LEAST_SHARE;
    let mut systems: Vec<(LoopSpan, f64)> = GameState::get_spans()
      .into_iter()
      .zip(self.systems.iter().map(|time| to_us(*time)))
      .filter(|(_, time)| *time >= least)
      .collect();

    systems.sort_by(|(_, left), (_, right)| right.total_cmp(left));

    let told: Vec<String> = systems
      .iter()
      .map(|(span, time)| format!("{} {time:.0}", span.get_name()))
      .collect();

    eprintln!(
      "{name}: {:.0} us a tick over {} ticks, {:.0} at worst, and {:.0} us a frame: {}",
      to_us(self.whole),
      self.ticks,
      self.worst.as_secs_f64() * 1e6,
      to_us(self.frames),
      told.join(", ")
    );
  }
}

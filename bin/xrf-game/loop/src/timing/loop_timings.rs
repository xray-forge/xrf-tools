use std::time::Duration;

use crate::timing::loop_timing::LoopTiming;

/// What the loop's ticks cost, as it publishes it beside its pace: the whole tick (its sleep left out), the state's
/// step, each span the state names within it, and the frame's assembly, in that order; how late each tick's work
/// began after its due instant; and how many ticks of the window began later than a tick's length. Means, worsts and
/// the late count cover the last whole window, about a second of ticks; the latest times move every tick.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LoopTimings {
  /// The ticks the last window held, none before the first window ended.
  pub window: Option<u32>,
  /// The tick, the step, the state's spans and the frame, in that order.
  pub spans: Vec<LoopTiming>,
  /// How far after its due instant a tick's work began.
  pub lateness: LoopTiming,
  /// The ticks of the last window whose work began later than `step` after they fell due; none before it ended.
  pub late_ticks: Option<u32>,
  /// The time between two ticks.
  pub step: Duration,
}

impl LoopTimings {
  /// The whole tick's work, from its commands to its witness, the sleep before it left out.
  pub const TICK: &'static str = "tick";

  /// The state's step within it, its commands applied.
  pub const STEP: &'static str = "step";

  /// The frame's assembly from the state after its step.
  pub const FRAME: &'static str = "frame";

  /// How far after its due instant a tick's work began.
  pub const LATENESS: &'static str = "lateness";

  /// The timing named `name`, among the spans or the lateness; none for no such name.
  pub fn find(&self, name: &str) -> Option<&LoopTiming> {
    self
      .spans
      .iter()
      .chain(std::iter::once(&self.lateness))
      .find(|timing| timing.name == name)
  }
}

impl Clone for LoopTimings {
  fn clone(&self) -> Self {
    Self {
      window: self.window,
      spans: self.spans.clone(),
      lateness: self.lateness,
      late_ticks: self.late_ticks,
      step: self.step,
    }
  }

  /// Copies `source` into the spans already held, so the loop publishing every tick allocates nothing.
  fn clone_from(&mut self, source: &Self) {
    self.window = source.window;
    self.spans.clone_from(&source.spans);
    self.lateness = source.lateness;
    self.late_ticks = source.late_ticks;
    self.step = source.step;
  }
}

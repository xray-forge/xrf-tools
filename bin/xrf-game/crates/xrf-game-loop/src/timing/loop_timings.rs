use std::time::Duration;

use crate::timing::loop_timing::LoopTiming;

/// Published tick costs: the whole tick without sleep, the state's step, its named spans, frame assembly and the
/// subscriptions' models, in that order; tick lateness; and the window's count of ticks late by more than a tick.
/// Means, worsts and the late count cover the last full window, about a second; latest times update every tick.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LoopTimings {
  /// Ticks in the last window; `None` before the first ended.
  pub window: Option<u32>,
  /// Tick, step, state spans, frame and models, in that order.
  pub spans: Vec<LoopTiming>,
  /// Delay between a tick's due instant and the start of its work.
  pub lateness: LoopTiming,
  /// Ticks in the last window that began more than `step` late; `None` before it ended.
  pub late_ticks: Option<u32>,
  /// Time between ticks.
  pub step: Duration,
}

impl LoopTimings {
  /// Whole tick work from commands to observer, excluding sleep.
  pub const TICK: &'static str = "tick";

  /// State step within the tick, including command application.
  pub const STEP: &'static str = "step";

  /// Frame assembly after the step.
  pub const FRAME: &'static str = "frame";

  /// Subscriptions' refresh after the frame: their keys found and the changed models built.
  pub const MODELS: &'static str = "models";

  /// Delay between a tick's due instant and the start of its work.
  pub const LATENESS: &'static str = "lateness";

  /// Finds the timing `name` among the spans or lateness.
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

  /// Copies `source` into the existing spans, so publishing every tick allocates nothing.
  fn clone_from(&mut self, source: &Self) {
    self.window = source.window;
    self.spans.clone_from(&source.spans);
    self.lateness = source.lateness;
    self.late_ticks = source.late_ticks;
    self.step = source.step;
  }
}

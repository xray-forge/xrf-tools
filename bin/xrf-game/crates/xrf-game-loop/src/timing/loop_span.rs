/// Named timed part of a step, the one [`crate::LoopState::get_span`] answers for a system and timed at the system's
/// place in [`crate::LoopState::SYSTEMS`]. The loop keeps its last, mean and worst time per second, so the state names
/// its systems while the loop knows none, and the state never holds times. Its name is also the profiler zone the loop
/// opens around the system's step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopSpan {
  name: &'static str,
}

impl LoopSpan {
  /// Creates a span shown as `name`.
  pub const fn new(name: &'static str) -> Self {
    Self { name }
  }

  /// Returns its readout and zone name.
  pub fn get_name(&self) -> &'static str {
    self.name
  }
}

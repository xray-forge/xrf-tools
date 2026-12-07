/// Named timed part of a step, timed at its place in [`crate::LoopState::SYSTEMS`]. The loop keeps its last, mean and
/// worst time per second, so the state names its systems while the loop knows none, and the state never holds times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopSpan {
  name: &'static str,
}

impl LoopSpan {
  /// Creates a span shown as `name`.
  pub const fn new(name: &'static str) -> Self {
    Self { name }
  }

  /// Returns its readout name.
  pub fn get_name(&self) -> &'static str {
    self.name
  }
}

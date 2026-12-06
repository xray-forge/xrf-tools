/// Named timed part of a step, by index in [`crate::LoopState::SYSTEMS`]. The loop keeps its last, mean and worst time
/// per second, so the state names its systems while the loop knows none, and the state never holds times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopSpan {
  index: usize,
  name: &'static str,
}

impl LoopSpan {
  /// Creates span `index`, shown as `name`.
  pub const fn new(index: usize, name: &'static str) -> Self {
    Self { index, name }
  }

  /// Returns its index in the state's spans.
  pub fn get_index(&self) -> usize {
    self.index
  }

  /// Returns its readout name.
  pub fn get_name(&self) -> &'static str {
    self.name
  }
}

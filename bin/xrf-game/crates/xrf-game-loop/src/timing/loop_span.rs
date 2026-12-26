/// Name of a timed part of a step, given by [`crate::LoopState::get_span`] for a system.
///
/// It is shown in timing readouts and names the profiler zone around the system's step. The times are kept by the loop
/// at the system's place in [`crate::LoopState::SYSTEMS`].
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

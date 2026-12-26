use xrf_error::XrfResult;

use crate::state::loop_state::LoopState;

/// Check that takes the state out after each step and puts back what it makes of it, as saving and loading would.
///
/// Later steps show whether the returned state behaves like the original. It changes the state, unlike an observer, so
/// only a session checking itself runs one. It receives the current tick and cannot move it.
pub trait LoopRoundTrip<S: LoopState>: Send {
  /// Takes `state` out at `tick`, between two steps, and puts it back, or leaves it unchanged.
  ///
  /// # Errors
  ///
  /// Returns why the state that came back differs; the loop faults and steps no further.
  fn round_trip(&mut self, tick: u64, state: &mut S) -> XrfResult<()>;
}

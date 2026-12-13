use xrf_error::XrfResult;

use crate::state::loop_state::LoopState;

/// A check run on the loop thread after each step, which takes the state out and puts what it makes of it back in its
/// place, as a save written and loaded again does, so the steps after it tell whether what came back steps on as the
/// state it replaced would have. Unlike an observer it steers the state, so a session runs one only to check itself.
/// It is handed the tick the state stands at and cannot move it.
pub trait LoopRoundTrip<S: LoopState>: Send {
  /// Takes `state`, standing at `tick` between two steps, out and puts it back, or leaves it as it is.
  ///
  /// # Errors
  ///
  /// Returns why what came back is not the state taken out; the loop faults on it and steps no further.
  fn round_trip(&mut self, tick: u64, state: &mut S) -> XrfResult<()>;
}

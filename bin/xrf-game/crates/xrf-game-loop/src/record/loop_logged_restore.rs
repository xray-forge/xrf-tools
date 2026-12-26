use xrf_error::XrfResult;

use crate::state::loop_state::LoopState;

/// Load that replaces the state it is given, taken from a recording.
pub type LoopLoggedLoad<S> = Box<dyn FnOnce(&mut S) -> XrfResult<()> + Send>;

/// Load a recorded session took between two ticks, which its replay takes at the same point.
///
/// `load` replaces the state, and the loop steps on from `tick`, where the loaded state was saved.
pub struct LoopLoggedRestore<S: LoopState> {
  pub tick: u64,
  pub load: LoopLoggedLoad<S>,
}

use xrf_error::XrfResult;

use crate::state::loop_state::LoopState;

/// What a logged load makes of the state it replaces.
pub type LoopLoggedLoad<S> = Box<dyn FnOnce(&mut S) -> XrfResult<()> + Send>;

/// A load a recorded session took between two ticks, kept so its replay takes it at the same point: what `load` makes
/// of the state replaces it, and the loop steps on from `tick`, the tick the state loaded was saved at.
pub struct LoopLoggedRestore<S: LoopState> {
  pub tick: u64,
  pub load: LoopLoggedLoad<S>,
}

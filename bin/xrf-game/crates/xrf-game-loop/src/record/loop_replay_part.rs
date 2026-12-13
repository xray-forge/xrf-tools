use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::state::loop_state::LoopState;

/// One stretch of a replayed session: the load it starts from, `None` for the session's start or once taken, and the
/// commands logged from there to the next load or the session's end.
pub(crate) struct LoopReplayPart<S: LoopState> {
  pub(crate) restore: Option<LoopLoggedRestore<S>>,
  pub(crate) log: LoopCommandLog<S::Command>,
}

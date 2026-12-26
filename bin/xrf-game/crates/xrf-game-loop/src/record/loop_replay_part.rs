use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_logged_restore::LoopLoggedRestore;
use crate::state::loop_state::LoopState;

/// Stretch of a replayed session between two loads: the load it starts from and the commands logged after it.
///
/// The load is `None` for the session's start or once taken.
pub(crate) struct LoopReplayPart<S: LoopState> {
  pub(crate) restore: Option<LoopLoggedRestore<S>>,
  pub(crate) log: LoopCommandLog<S::Command>,
}

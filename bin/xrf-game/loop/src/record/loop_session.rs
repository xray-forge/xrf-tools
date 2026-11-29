use std::task::Waker;

use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_witness::LoopWitness;
use crate::state::loop_state::LoopState;
use crate::thread::loop_pause_reason::LoopPauseReason;

/// Where a loop's commands come from, who watches it step, whom it wakes and whether it starts held. By default they
/// are the live ones sent to it, unwatched, it wakes nobody and it ticks from its start.
pub struct LoopSession<S: LoopState> {
  /// A recorded session to step again: until the log's end each tick takes the log's commands for it and live ones
  /// are let go; from its end the loop takes live commands, so a replay may be played on from.
  pub replay: Option<LoopCommandLog<S::Command>>,
  pub witness: Option<Box<dyn LoopWitness<S>>>,
  /// Whom the loop's thread wakes as it publishes each frame, the step's events queued before it, and as it stops:
  /// presentation, where it rests between its own work rather than looking for them.
  pub waker: Option<Waker>,
  /// The hold the loop starts under, still at its first tick until let go or stepped, so a replay can be stepped
  /// through from its start; none for a loop that ticks at once.
  pub paused_by: Option<LoopPauseReason>,
}

impl<S: LoopState> Default for LoopSession<S> {
  fn default() -> Self {
    Self {
      replay: None,
      witness: None,
      waker: None,
      paused_by: None,
    }
  }
}

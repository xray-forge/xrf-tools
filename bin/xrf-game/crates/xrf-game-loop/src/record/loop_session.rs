use std::task::Waker;

use crate::record::loop_command_log::LoopCommandLog;
use crate::record::loop_observer::LoopObserver;
use crate::state::loop_state::LoopState;
use crate::thread::loop_pause_reason::LoopPauseReason;

/// Loop session setup: command source, observer, waker, and whether it starts held. By default it takes live commands,
/// has no observer or waker, and ticks from the start.
pub struct LoopSession<S: LoopState> {
  /// Recorded session to replay: until the log ends each tick takes the logged commands and drops live ones; afterwards
  /// live commands play on.
  pub replay: Option<LoopCommandLog<S::Command>>,
  pub observer: Option<Box<dyn LoopObserver<S>>>,
  /// Waker the loop thread wakes after each frame (with its events queued first) and on stop, so presentation can rest
  /// between its own work.
  pub waker: Option<Waker>,
  /// Hold the loop starts under, still at its first tick until released or stepped, so replays can be stepped from the
  /// start; `None` ticks at once.
  pub paused_by: Option<LoopPauseReason>,
}

impl<S: LoopState> Default for LoopSession<S> {
  fn default() -> Self {
    Self {
      replay: None,
      observer: None,
      waker: None,
      paused_by: None,
    }
  }
}

use std::task::Waker;

use crate::record::loop_observer::LoopObserver;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::state::loop_state::LoopState;
use crate::thread::loop_pause_reason::LoopPauseReason;

/// Loop session setup: command source, observer, round trip, waker, whether it starts held and whether its replay
/// fast-forwards. By default it takes live commands, has no observer, round trip or waker, and ticks from the start at
/// its clock's rate.
pub struct LoopSession<S: LoopState> {
  /// Recorded session to replay: until it ends each tick takes the logged commands and drops live ones, and each load
  /// it logged is taken where it was; afterwards live commands play on. At a command its log does not hold it waits to
  /// be supplied it (`LoopSnapshots::get_awaited`, `GameLoop::supply`).
  pub replay: Option<LoopReplay<S>>,
  pub observer: Option<Box<dyn LoopObserver<S>>>,
  /// Check that takes the state out and puts it back after each step, before its frame is published and the observer
  /// sees it, so the observer's view of the state is of what came back.
  pub round_trip: Option<Box<dyn LoopRoundTrip<S>>>,
  /// Waker the loop thread wakes after each frame (with its events queued first) and on stop, so presentation can rest
  /// between its own work.
  pub waker: Option<Waker>,
  /// Hold the loop starts under, still at its first tick until released or stepped, so replays can be stepped from the
  /// start, or after that tick for a state that has not begun (`LoopState::has_begun`); `None` ticks at once.
  pub paused_by: Option<LoopPauseReason>,
  /// Whether the replay's ticks step back to back rather than each at its instant, so a check of a recording takes
  /// the time its steps take; from the replay's end the loop keeps its clock's rate again.
  pub is_fast_forward: bool,
}

impl<S: LoopState> Default for LoopSession<S> {
  fn default() -> Self {
    Self {
      replay: None,
      observer: None,
      round_trip: None,
      waker: None,
      paused_by: None,
      is_fast_forward: false,
    }
  }
}

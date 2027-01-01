use std::task::Waker;

use crate::record::loop_observer::LoopObserver;
use crate::record::loop_replay::LoopReplay;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::state::loop_state::LoopState;
use crate::thread::loop_pause_reason::LoopPauseReason;

/// Setup of a loop session.
///
/// By default it takes live commands, has no observer, round trip or waker, and ticks at its clock's rate from the
/// start.
pub struct LoopSession<S: LoopState> {
  /// Recorded session to replay; live commands are dropped until it ends and taken afterwards.
  ///
  /// Each logged command and load is taken at its recorded tick. At a command its log does not hold, the loop waits
  /// until it is supplied (`LoopSnapshots::get_awaited`, `GameLoop::supply`).
  pub replay: Option<LoopReplay<S>>,
  pub observer: Option<Box<dyn LoopObserver<S>>>,
  /// Check that takes the state out and puts it back after each step, before the frame is published and the observer
  /// sees it.
  pub round_trip: Option<Box<dyn LoopRoundTrip<S>>>,
  /// Waker called after each frame, once its events are queued, after each answered control and on stop.
  pub waker: Option<Waker>,
  /// Holds the loop starts under, so a replay can be stepped from the start; without any it ticks at once.
  ///
  /// The loop is held at its first tick, or at the tick after for a state that has not begun.
  pub paused_by: Vec<LoopPauseReason>,
  /// Whether the replay's ticks step back to back; after the replay ends, the loop keeps its clock's rate.
  pub is_fast_forward: bool,
}

impl<S: LoopState> Default for LoopSession<S> {
  fn default() -> Self {
    Self {
      replay: None,
      observer: None,
      round_trip: None,
      waker: None,
      paused_by: Vec::new(),
      is_fast_forward: false,
    }
  }
}

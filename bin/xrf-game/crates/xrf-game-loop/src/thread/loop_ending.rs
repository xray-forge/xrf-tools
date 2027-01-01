use std::thread;

use crate::snapshot::loop_status::LoopStatus;
use crate::state::loop_state::LoopState;
use crate::thread::loop_outlets::LoopOutlets;

/// Guard that records how the thread ended and wakes the reader.
///
/// A panic is recorded as a fault and anything else as a stop, unless a fault was recorded first.
pub(crate) struct LoopEnding<S: LoopState> {
  pub outlets: LoopOutlets<S>,
  /// Tick stepped last as the thread's current turn began.
  pub tick: u64,
}

impl<S: LoopState> Drop for LoopEnding<S> {
  fn drop(&mut self) {
    if thread::panicking() {
      self
        .outlets
        .snapshots
        .fault(self.tick, String::from("the game loop's thread panicked"));
    } else {
      self.outlets.snapshots.end(LoopStatus::Stopped);
    }

    self.outlets.wake();
  }
}

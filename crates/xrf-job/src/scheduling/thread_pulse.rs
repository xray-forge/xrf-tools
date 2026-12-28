use crate::scheduling::system_thread_id::SystemThreadId;

/// Reading of a thread's heartbeat.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThreadPulse {
  pub name: &'static str,
  pub thread: SystemThreadId,
  /// Count that changes with every turn and rest, odd during a turn.
  pub(crate) beats: u64,
}

impl ThreadPulse {
  /// Returns whether the thread is in the same turn as at `earlier`, a reading of the same heartbeat.
  pub fn is_same_turn(&self, earlier: &Self) -> bool {
    let is_same_heartbeat: bool = self.thread == earlier.thread && self.name == earlier.name;

    is_same_heartbeat && self.beats == earlier.beats && self.beats % 2 == 1
  }
}

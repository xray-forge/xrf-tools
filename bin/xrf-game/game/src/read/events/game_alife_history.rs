use std::collections::VecDeque;

use xrf_game_alife::AlifeEvent;
use xrf_game_loop::LoopEvent;

/// Last [`Self::CAPACITY`] A-Life events in order with their ticks, and how many older ones were dropped. It belongs to
/// presentation, kept on the main thread from events play takes, and never reaches the loop, state, digests or
/// recordings. Events name objects by id, as `inspect` and `find` take them.
#[derive(Debug, Default)]
pub(crate) struct GameAlifeHistory {
  /// Entries, oldest first.
  entries: VecDeque<LoopEvent<AlifeEvent>>,
  /// Events dropped since start to stay within capacity.
  dropped: u64,
}

impl GameAlifeHistory {
  /// Capacity, matching the drawer's log ring; fits an update switching a whole large level online (1,550 objects).
  pub(crate) const CAPACITY: usize = 5_000;

  /// Keeps `event` from the step at `tick` as the newest, dropping the oldest at capacity.
  pub(crate) fn keep(&mut self, tick: u64, event: AlifeEvent) {
    if self.entries.len() == Self::CAPACITY {
      self.entries.pop_front();
      self.dropped += 1;
    }

    self.entries.push_back(LoopEvent { tick, event });
  }

  /// Returns the number dropped since start.
  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped
  }

  /// Returns the number ever kept, dropped ones included, so readers can tell whether anything new came.
  pub(crate) fn get_told(&self) -> u64 {
    self.dropped + self.entries.len() as u64
  }

  /// Returns the oldest held tick; `None` when empty.
  pub(crate) fn get_oldest_tick(&self) -> Option<u64> {
    self.entries.front().map(|entry| entry.tick)
  }

  /// Returns the newest held tick; `None` when empty.
  pub(crate) fn get_newest_tick(&self) -> Option<u64> {
    self.entries.back().map(|entry| entry.tick)
  }

  /// Iterates held events, newest first.
  pub(crate) fn iter_newest(&self) -> impl Iterator<Item = &LoopEvent<AlifeEvent>> {
    self.entries.iter().rev()
  }
}

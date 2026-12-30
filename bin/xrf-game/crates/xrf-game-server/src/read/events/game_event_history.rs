use xrf_collections::VecDeque;

use crate::read::events::game_history_event::GameHistoryEvent;

/// Last `CAPACITY` events of one kind since the game began or was loaded, in tick order. Kept outside the loop, so it
/// is never part of the state, digests or recordings.
#[derive(Debug)]
pub struct GameEventHistory<E, const CAPACITY: usize> {
  /// Entries, oldest first.
  entries: VecDeque<GameHistoryEvent<E>>,
  /// Events dropped to stay within capacity.
  dropped: u64,
  /// Changes since the history was created.
  revision: u64,
  /// Loads the loop had put in place at the last event or frame seen.
  restores: u64,
}

impl<E, const CAPACITY: usize> Default for GameEventHistory<E, CAPACITY> {
  fn default() -> Self {
    Self {
      entries: VecDeque::new(),
      dropped: 0,
      revision: 0,
      restores: 0,
    }
  }
}

impl<E, const CAPACITY: usize> GameEventHistory<E, CAPACITY> {
  /// Maximum number of events.
  pub const CAPACITY: usize = CAPACITY;

  /// Adds `event` of the step at `tick`, and drops the oldest event when full.
  pub fn keep(&mut self, tick: u64, event: E) {
    if self.entries.len() == CAPACITY {
      self.entries.pop_front();
      self.dropped += 1;
    }

    self.entries.push_back(GameHistoryEvent { tick, event });
    self.revision += 1;
  }

  /// Starts the history anew when `restores`, the loop's count of loads, changed since the last call. A loaded game has
  /// a past of its own, and its tick may be before or after the replaced game's.
  pub(crate) fn follow_restores(&mut self, restores: u64) {
    if self.restores == restores {
      return;
    }

    self.restores = restores;
    self.entries.clear();
    self.dropped = 0;
    self.revision += 1;
  }

  /// Returns the number of events dropped to stay within capacity.
  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped
  }

  /// Returns a number that grows with every event added and every new start, so a view knows when to read again.
  pub fn get_revision(&self) -> u64 {
    self.revision
  }

  /// Returns the loop's count of loads that the history follows.
  pub(crate) fn get_restores(&self) -> u64 {
    self.restores
  }

  /// Returns the oldest held tick; `None` when empty.
  pub(crate) fn get_oldest_tick(&self) -> Option<u64> {
    self.entries.front().map(|entry| entry.tick)
  }

  /// Returns the newest held tick; `None` when empty.
  pub(crate) fn get_newest_tick(&self) -> Option<u64> {
    self.entries.back().map(|entry| entry.tick)
  }

  /// Returns the held events, newest first.
  pub(crate) fn iter_newest(&self) -> impl Iterator<Item = &GameHistoryEvent<E>> {
    self.entries.iter().rev()
  }
}

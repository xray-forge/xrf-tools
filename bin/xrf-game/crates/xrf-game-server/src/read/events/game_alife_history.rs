use xrf_collections::VecDeque;
use xrf_game_alife::AlifeEvent;
use xrf_game_loop::LoopEvent;

/// Last [`Self::CAPACITY`] A-Life events in order. Kept outside the loop, so it is never part of the state, digests or
/// recordings.
#[derive(Debug, Default)]
pub struct GameAlifeHistory {
  /// Entries, oldest first.
  entries: VecDeque<LoopEvent<AlifeEvent>>,
  /// Events dropped since the start to stay within capacity.
  dropped: u64,
}

impl GameAlifeHistory {
  /// Maximum number of events, enough for an update that switches a whole large level online (1,550 objects).
  pub const CAPACITY: usize = 5_000;

  /// Adds `event` of the step at `tick`, and drops the oldest event when full.
  pub fn keep(&mut self, tick: u64, event: AlifeEvent) {
    if self.entries.len() == Self::CAPACITY {
      self.entries.pop_front();
      self.dropped += 1;
    }

    self.entries.push_back(LoopEvent { tick, event });
  }

  /// Returns the number of events dropped since the start.
  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped
  }

  /// Returns the number of events ever added, dropped ones included, which shows whether anything new came.
  pub fn get_told(&self) -> u64 {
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

  /// Returns the held events, newest first.
  pub(crate) fn iter_newest(&self) -> impl Iterator<Item = &LoopEvent<AlifeEvent>> {
    self.entries.iter().rev()
  }
}

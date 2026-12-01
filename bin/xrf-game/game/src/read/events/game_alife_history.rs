use std::collections::VecDeque;

use xrf_game_alife::AlifeEvent;
use xrf_game_loop::LoopEvent;

/// What A-Life told the running game, its last [`Self::CAPACITY`] events in the order its steps told them, each with
/// the tick that told it, and how many older ones were let go since the game began. Presentation's, kept on the main
/// thread from the events play takes, and gone with the running game: it never reaches the loop, the state, a digest or
/// a recording. Nothing is held before the first event comes, and nothing is asked of the loop to keep one: an event
/// names its object by id, which `inspect` and `find` name.
#[derive(Debug, Default)]
pub(crate) struct GameAlifeHistory {
  /// The oldest first.
  entries: VecDeque<LoopEvent<AlifeEvent>>,
  /// Let go to keep within the capacity since the game began.
  dropped: u64,
}

impl GameAlifeHistory {
  /// How many events it keeps, as the drawer's log ring keeps its entries: an update switching a whole level online
  /// (1,550 objects on a large one) still fits.
  pub(crate) const CAPACITY: usize = 5_000;

  /// Keeps `event`, told by the step from `tick`, as the newest, letting the oldest go where it holds its capacity.
  pub(crate) fn keep(&mut self, tick: u64, event: AlifeEvent) {
    if self.entries.len() == Self::CAPACITY {
      self.entries.pop_front();
      self.dropped += 1;
    }

    self.entries.push_back(LoopEvent { tick, event });
  }

  /// How many events it let go since the game began.
  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped
  }

  /// How many events were ever kept, those let go among them: grows with each event, so a reader tells whether
  /// anything came since it last looked.
  pub(crate) fn get_told(&self) -> u64 {
    self.dropped + self.entries.len() as u64
  }

  /// The tick of the oldest event it holds, none while it holds none.
  pub(crate) fn get_oldest_tick(&self) -> Option<u64> {
    self.entries.front().map(|entry| entry.tick)
  }

  /// The tick of the newest event it holds, none while it holds none.
  pub(crate) fn get_newest_tick(&self) -> Option<u64> {
    self.entries.back().map(|entry| entry.tick)
  }

  /// The events it holds, the newest first.
  pub(crate) fn iter_newest(&self) -> impl Iterator<Item = &LoopEvent<AlifeEvent>> {
    self.entries.iter().rev()
  }
}

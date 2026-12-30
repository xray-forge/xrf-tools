use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::events::game_events_reading::GameEventsReading;

/// Page of the newest A-Life events, returned by the bridge `events` read and shown by `alife events`.
pub type GameAlifeEventsReading = GameEventsReading<GameAlifeEventReading>;

impl GameAlifeEventsReading {
  /// Console answer for an empty history.
  pub(crate) const NOTHING_TOLD: &'static str = "A-Life told nothing since the game began or was loaded";

  /// Creates a page of the newest `rows` events of `history` after `after_tick`, or of all when `None`.
  pub fn of(history: &GameAlifeHistory, after_tick: Option<u64>, rows: usize) -> Self {
    Self::page(history, after_tick, rows, |_| true, GameAlifeEventReading::of)
  }

  /// Describes the page as console lines: one per event, then the counts of further and dropped events.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.newest_tick.is_none() {
      return vec![String::from(Self::NOTHING_TOLD)];
    }

    self.describe_page(
      GameAlifeEventReading::describe,
      "alife events <count>",
      GameAlifeHistory::CAPACITY,
    )
  }
}

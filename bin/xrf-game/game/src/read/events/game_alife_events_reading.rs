use serde::Serialize;

use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_history::GameAlifeHistory;

/// A page of A-Life's history: the newest events told after a tick, as many as asked at most, with how many more
/// matched past them, how many the history let go since the game began, and the ticks of the oldest and newest events
/// it holds. What the bridge's `events` read writes and the console's `alife_events` says.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeEventsReading {
  /// The newest first.
  pub events: Vec<GameAlifeEventReading>,
  /// How many events the history let go since the game began, to keep within its capacity.
  pub dropped: u64,
  /// The tick of the oldest event the history holds, null while it holds none.
  pub oldest_tick: Option<u64>,
  /// The tick of the newest event the history holds, null while it holds none.
  pub newest_tick: Option<u64>,
  /// How many more events told after the tick asked are held past the events listed.
  pub more_matched: usize,
}

impl GameAlifeEventsReading {
  /// How many events a read lists unless asked for more: the panels' 50.
  pub(crate) const ROWS: usize = 50;

  /// What the console says while the history holds no event.
  pub(crate) const NOTHING_TOLD: &'static str = "A-Life told nothing since the game began";

  /// The newest `rows` events of `history` told after `after_tick`, or of all it holds where none is given.
  pub(crate) fn of(history: &GameAlifeHistory, after_tick: Option<u64>, rows: usize) -> Self {
    // The history holds its events in the order their ticks stepped, so those after the tick are its newest.
    let mut matched = history
      .iter_newest()
      .take_while(|told| after_tick.is_none_or(|after| told.tick > after));
    let events: Vec<GameAlifeEventReading> = matched.by_ref().take(rows).map(GameAlifeEventReading::of).collect();

    Self {
      events,
      dropped: history.get_dropped(),
      oldest_tick: history.get_oldest_tick(),
      newest_tick: history.get_newest_tick(),
      more_matched: matched.count(),
    }
  }

  /// The console's lines: an event a line, the newest first, then how many more matched and how many the history let
  /// go; or that it holds nothing yet.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.newest_tick.is_none() {
      return vec![String::from(Self::NOTHING_TOLD)];
    }

    let mut lines: Vec<String> = self.events.iter().map(GameAlifeEventReading::describe).collect();

    if self.more_matched > 0 {
      let kept: &str = if self.more_matched == 1 {
        "event is"
      } else {
        "events are"
      };

      lines.push(format!(
        "{} older {kept} kept: ask for more, as alife_events <count>",
        self.more_matched
      ));
    }

    if self.dropped > 0 {
      let dropped: &str = if self.dropped == 1 { "event" } else { "events" };

      lines.push(format!(
        "The history let go {} {dropped} told before tick {}; it keeps the last {}",
        self.dropped,
        self.oldest_tick.unwrap_or_default(),
        GameAlifeHistory::CAPACITY
      ));
    }

    lines
  }
}

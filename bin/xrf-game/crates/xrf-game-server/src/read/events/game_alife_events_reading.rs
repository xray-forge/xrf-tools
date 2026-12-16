use serde::Serialize;

use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_history::GameAlifeHistory;

/// Page of A-Life history: up to the requested newest events after a tick, with further matches, events dropped since
/// start, and the oldest and newest held ticks. Written by the bridge `events` read and said by `alife events`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeEventsReading {
  /// Events, newest first.
  pub events: Vec<GameAlifeEventReading>,
  /// Events dropped since start to stay within capacity.
  pub(crate) dropped: u64,
  /// Oldest held tick; null when empty.
  pub(crate) oldest_tick: Option<u64>,
  /// Newest held tick; null when empty.
  pub(crate) newest_tick: Option<u64>,
  /// Further matching events beyond those listed.
  pub(crate) more_matched: usize,
}

impl GameAlifeEventsReading {
  /// Default listed events, the panels' 50.
  pub const ROWS: usize = 50;

  /// Most events a page lists, the bridge `events` read's bound too.
  pub const MOST_ROWS: u64 = GameAlifeRead::MOST_ROWS;

  /// Console answer while the history is empty.
  pub(crate) const NOTHING_TOLD: &'static str = "A-Life told nothing since the game began";

  /// Creates a page of the newest `rows` events of `history` after `after_tick`, or of all when `None`.
  pub fn of(history: &GameAlifeHistory, after_tick: Option<u64>, rows: usize) -> Self {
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

  /// Describes the page as console lines: one per event, newest first, then further and dropped counts, or that nothing
  /// was told.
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
        "{} older {kept} kept: ask for more, as alife events <count>",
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

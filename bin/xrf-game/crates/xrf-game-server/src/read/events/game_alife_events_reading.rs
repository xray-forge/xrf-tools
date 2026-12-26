use serde::Serialize;

use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_history::GameAlifeHistory;

/// Page of the newest A-Life events, returned by the bridge `events` read and shown by `alife events`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeEventsReading {
  /// Events, newest first.
  pub events: Vec<GameAlifeEventReading>,
  /// Events dropped since the start to stay within capacity.
  pub(crate) dropped: u64,
  /// Oldest held tick; null when empty.
  pub(crate) oldest_tick: Option<u64>,
  /// Newest held tick; null when empty.
  pub(crate) newest_tick: Option<u64>,
  /// Matching events not listed on the page.
  pub(crate) more_matched: usize,
}

impl GameAlifeEventsReading {
  /// Default number of events listed.
  pub const ROWS: usize = 50;

  /// Maximum number of events listed, also by the bridge `events` read.
  pub const MOST_ROWS: u64 = GameAlifeRead::MOST_ROWS;

  /// Console answer for an empty history.
  pub(crate) const NOTHING_TOLD: &'static str = "A-Life told nothing since the game began";

  /// Creates a page of the newest `rows` events of `history` after `after_tick`, or of all when `None`.
  pub fn of(history: &GameAlifeHistory, after_tick: Option<u64>, rows: usize) -> Self {
    // Events are held in tick order, so those after `after_tick` are the newest.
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

  /// Describes the page as console lines: one per event, then the counts of further and dropped events.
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

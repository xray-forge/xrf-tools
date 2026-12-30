use serde::Serialize;

use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::events::game_event_history::GameEventHistory;
use crate::read::events::game_history_event::GameHistoryEvent;

/// Page of the newest events of a history, each read as `R`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEventsReading<R> {
  /// Events, newest first.
  pub events: Vec<R>,
  /// Events dropped to stay within capacity.
  pub(crate) dropped: u64,
  /// Oldest held tick; null when empty.
  pub(crate) oldest_tick: Option<u64>,
  /// Newest held tick; null when empty.
  pub(crate) newest_tick: Option<u64>,
  /// Saves loaded in place since the game was opened. A change means that the history started anew.
  pub(crate) restores: u64,
  /// Matching events not listed on the page.
  pub(crate) more_matched: usize,
}

impl<R> GameEventsReading<R> {
  /// Default number of events listed.
  pub const ROWS: usize = 50;

  /// Maximum number of events listed, also by the bridge's reads.
  pub const MOST_ROWS: u64 = GameAlifeRead::MOST_ROWS;

  /// Creates a page of the newest `rows` events of `history` that `is_matched` takes, after `after_tick`, or of all
  /// ticks when `None`. `read` creates the reading of each.
  pub(crate) fn page<E, const CAPACITY: usize>(
    history: &GameEventHistory<E, CAPACITY>,
    after_tick: Option<u64>,
    rows: usize,
    is_matched: impl Fn(&E) -> bool,
    read: impl Fn(&GameHistoryEvent<E>) -> R,
  ) -> Self {
    // Events are held in tick order, so those after `after_tick` are the newest.
    let mut matched = history
      .iter_newest()
      .take_while(|told| after_tick.is_none_or(|after| told.tick > after))
      .filter(|told| is_matched(&told.event));
    let events: Vec<R> = matched.by_ref().take(rows).map(read).collect();

    Self {
      events,
      dropped: history.get_dropped(),
      oldest_tick: history.get_oldest_tick(),
      newest_tick: history.get_newest_tick(),
      restores: history.get_restores(),
      more_matched: matched.count(),
    }
  }

  /// Describes the page as console lines: one per event by `describe`, then the counts of further and dropped events
  /// of a history that keeps `capacity`. `more` is the command line that lists more.
  pub(crate) fn describe_page(&self, describe: impl Fn(&R) -> String, more: &str, capacity: usize) -> Vec<String> {
    let mut lines: Vec<String> = self.events.iter().map(describe).collect();

    if self.more_matched > 0 {
      let kept: &str = if self.more_matched == 1 {
        "event is"
      } else {
        "events are"
      };

      lines.push(format!(
        "{} older {kept} kept: ask for more, as {more}",
        self.more_matched
      ));
    }

    if self.dropped > 0 {
      let dropped: &str = if self.dropped == 1 { "event" } else { "events" };

      lines.push(format!(
        "The history let go {} {dropped} told before tick {}; it keeps the last {capacity}",
        self.dropped,
        self.oldest_tick.unwrap_or_default(),
      ));
    }

    lines
  }
}

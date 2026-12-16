use xrf_game_alife::AlifeSwitchDirection;

use crate::fixtures::fixture_alife_history::{history, switched};
use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::events::game_alife_history::GameAlifeHistory;

/// Returns the ticks and objects of the events in `reading`, in order.
fn list_told(reading: &GameAlifeEventsReading) -> Vec<(u64, u64)> {
  reading
    .events
    .iter()
    .map(|event| (event.tick, event.object_id.get_raw()))
    .collect()
}

#[test]
fn reads_the_newest_events_after_a_tick_with_how_many_more_matched() {
  let history: GameAlifeHistory = history();
  let all: GameAlifeEventsReading = GameAlifeEventsReading::of(&history, None, GameAlifeEventsReading::ROWS);

  assert_eq!(
    list_told(&all),
    [(30, 4), (20, 3), (10, 2), (10, 1)],
    "the newest first"
  );
  assert_eq!((all.oldest_tick, all.newest_tick), (Some(10), Some(30)));
  assert_eq!((all.dropped, all.more_matched), (0, 0));
  assert_eq!(
    all.events[1].kind,
    GameAlifeEventKindReading::Switched { direction: "offline" }
  );

  let after: GameAlifeEventsReading = GameAlifeEventsReading::of(&history, Some(10), 50);

  assert_eq!(list_told(&after), [(30, 4), (20, 3)], "only those told after the tick");
  assert_eq!(after.more_matched, 0);

  let one: GameAlifeEventsReading = GameAlifeEventsReading::of(&history, Some(10), 1);

  assert_eq!(list_told(&one), [(30, 4)]);
  assert_eq!(one.more_matched, 1, "the older one after the tick left out");

  let none: GameAlifeEventsReading = GameAlifeEventsReading::of(&history, Some(30), 50);

  assert!(none.events.is_empty() && none.more_matched == 0);
  assert_eq!(none.newest_tick, Some(30), "the history's ticks whatever matched");

  assert_eq!(GameAlifeEventsReading::of(&history, None, 0).more_matched, 4);
}

#[test]
fn says_each_event_a_line_the_newest_first_then_what_is_left_out() {
  let mut history: GameAlifeHistory = history();

  assert_eq!(
    GameAlifeEventsReading::of(&history, None, 2).describe(),
    [
      "Tick 30: 4 switched online",
      "Tick 20: 3 switched offline",
      "2 older events are kept: ask for more, as alife events <count>",
    ]
  );
  assert_eq!(
    GameAlifeEventsReading::of(&GameAlifeHistory::default(), None, 50).describe(),
    [GameAlifeEventsReading::NOTHING_TOLD]
  );

  for tick in 0..GameAlifeHistory::CAPACITY as u64 {
    history.keep(100 + tick, switched(5, AlifeSwitchDirection::Online));
  }

  let lines: Vec<String> = GameAlifeEventsReading::of(&history, None, 1).describe();

  assert_eq!(
    lines.last().map(String::as_str),
    Some("The history let go 4 events told before tick 100; it keeps the last 5000")
  );
}

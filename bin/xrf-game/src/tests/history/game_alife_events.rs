use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_console::ConsoleAnswer;
use xrf_game_devtools::{DevtoolsAlife, DevtoolsAlifeRequest, DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::ObjectId;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_wire::GameReadSubject;

use crate::console::game_console::GameConsole;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_read_reply::GameReadReply;
use crate::devtools::game_alife_panel::GameAlifePanel;
use crate::devtools::game_panel_ask::GamePanelAsk;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_status_shown::GameStatusShown;
use crate::render::game_frame_times::GameFrameTimes;
use crate::spawn::game_start::GameStart;
use crate::state::game_state::GameState;
use crate::tests::fixture_states::{CommandCount, start_loop, state};
use crate::tests::fixtures::{console, create_lent, run_line, wait_line};
use crate::view::game_camera_manager::GameCameraManager;

/// Creates the event of object `index` switched `direction`.
fn switched(index: u32, direction: AlifeSwitchDirection) -> AlifeEvent {
  AlifeEvent::Switched {
    id: ObjectId::of_index(index),
    direction,
  }
}

/// Creates a history with objects 1 and 2 online at tick 10, object 3 offline at tick 20 and object 4 online at tick
/// 30.
fn history() -> GameAlifeHistory {
  let mut history: GameAlifeHistory = GameAlifeHistory::default();

  history.keep(10, switched(1, AlifeSwitchDirection::Online));
  history.keep(10, switched(2, AlifeSwitchDirection::Online));
  history.keep(20, switched(3, AlifeSwitchDirection::Offline));
  history.keep(30, switched(4, AlifeSwitchDirection::Online));
  history
}

/// Returns the ticks and objects of the events in `reading`, in order.
fn list_told(reading: &GameAlifeEventsReading) -> Vec<(u64, u64)> {
  reading
    .events
    .iter()
    .map(|event| (event.tick, event.object_id.get_raw()))
    .collect()
}

/// Presentation state for status reads; never called by an events read.
fn never_shown() -> GameStatusShown {
  panic!("an events read assembled the status's presentation")
}

/// Runs the bridge events read of `history` (`None` for no game) after `after_tick`, up to `rows`.
fn read_events(
  history: Option<&GameAlifeHistory>,
  after_tick: Option<u64>,
  rows: Option<u64>,
) -> Result<Value, String> {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  match GameControlRead::default().read(
    GameReadSubject::Events { after_tick, rows },
    &GamePanelContext {
      alife_history: history,
      ..create_lent(&store, &frame_times)
    },
    never_shown,
  ) {
    GameReadReply::Now(answer) => answer,
    GameReadReply::Later(_) => panic!("an events read answers at once: the history is presentation's"),
  }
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
      "2 older events are kept: ask for more, as alife_events <count>",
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

#[test]
fn answers_the_bridges_events_read_as_json_each_kind_with_its_own_fields() {
  let history: GameAlifeHistory = history();
  let read: Value = read_events(Some(&history), Some(10), Some(1)).expect("an events reading");

  assert_eq!(
    read,
    json!({
      "events": [{ "tick": 30, "objectId": 4, "kind": "switched", "direction": "online" }],
      "dropped": 0,
      "oldestTick": 10,
      "newestTick": 30,
      "moreMatched": 1,
    })
  );
  assert_eq!(
    serde_json::to_value(GameAlifeEventReading {
      tick: 20,
      object_id: ObjectId::of_index(3),
      kind: GameAlifeEventKindReading::Switched { direction: "offline" },
    })
    .expect("an event as JSON"),
    json!({ "tick": 20, "objectId": 3, "kind": "switched", "direction": "offline" })
  );

  // The panels' count unless asked, and every field present while the history holds nothing.
  let all: Value = read_events(Some(&history), None, None).expect("an events reading");

  assert_eq!(all["events"].as_array().map(Vec::len), Some(4));

  let empty: Value = read_events(Some(&GameAlifeHistory::default()), None, None).expect("an events reading");

  assert_eq!(
    empty,
    json!({ "events": [], "dropped": 0, "oldestTick": null, "newestTick": null, "moreMatched": 0 })
  );
  assert_eq!(
    read_events(None, None, None),
    Err(String::from(
      "No game runs: wait for the one opening, or start one with 'start <spawn>'"
    ))
  );
}

/// Fills `panel` as a build would with `history` lent, or `None` for no game.
fn fill(panel: &mut GameAlifePanel, history: Option<&GameAlifeHistory>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    alife_history: history,
    ..create_lent(&store, &frame_times)
  });
}

#[test]
fn fills_the_panels_events_the_newest_first_a_row_clicked_inspecting_its_object() {
  let mut history: GameAlifeHistory = history();
  let mut panel: GameAlifePanel = GameAlifePanel::default();

  fill(&mut panel, Some(&history));

  let alife: &mut DevtoolsAlife = panel.get_view_mut().get_alife_mut();

  assert_eq!(
    alife.events.format_lines(),
    [
      "tick  id  event",
      "  30   4  switched online",
      "  20   3  switched offline",
      "  10   2  switched online",
      "  10   1  switched online",
    ]
  );

  alife.ask(DevtoolsAlifeRequest::Event(1));
  alife.ask(DevtoolsAlifeRequest::Event(9));

  assert_eq!(
    panel.take_asks(),
    [GamePanelAsk::Console(String::from("inspect 3"))],
    "the object of the second newest; a row the table lacks asks nothing"
  );

  // Nothing new told: the rows are left as they were made, so a build with nothing new makes nothing.
  panel.get_view_mut().get_alife_mut().events = DevtoolsTable::new(vec![DevtoolsTableColumn::number("tick")]);
  fill(&mut panel, Some(&history));

  assert!(panel.get_view_mut().get_alife_mut().events.is_empty());

  history.keep(40, switched(6, AlifeSwitchDirection::Offline));
  fill(&mut panel, Some(&history));

  assert_eq!(
    panel.get_view_mut().get_alife_mut().events.get_rows()[0],
    ["40", "6", "switched offline"]
  );

  fill(&mut panel, None);

  assert!(
    panel.get_view_mut().get_alife_mut().events.is_empty(),
    "no game's events once none runs"
  );
}

#[test]
fn reads_the_history_and_the_hooks_sending_a_recorded_session_nothing() {
  let seen: Arc<AtomicUsize> = Arc::default();
  let game: GameLoop<GameState> = start_loop(
    GameState {
      hooks: GameStart::create_hooks().expect("the game's hooks"),
      ..state()
    },
    LoopSession {
      observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
      ..LoopSession::default()
    },
  );
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut console: GameConsole = console();

  for line in ["alife_events", "alife_events 3", "hooks"] {
    let answer: ConsoleAnswer = wait_line(&mut run_line(&mut console, Some(&game), &camera_manager, line));

    assert!(!answer.is_failed, "{line}: {answer:?}");
  }

  read_events(Some(&history()), Some(0), None).expect("an events reading");

  let tick: u64 = game.get_snapshots().get_latest().map_or(0, |latest| latest.tick);
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  // A few ticks on, so a command sent by any of it would have been taken.
  while game
    .get_snapshots()
    .get_latest()
    .is_none_or(|latest| latest.tick < tick + 3)
  {
    assert!(Instant::now() < deadline, "the loop stopped ticking");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(seen.load(Ordering::Relaxed), 0, "no command reached the loop");
}

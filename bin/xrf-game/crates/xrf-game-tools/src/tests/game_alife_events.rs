use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xrf_game_alife::AlifeSwitchDirection;
use xrf_game_console::ConsoleAnswer;
use xrf_game_devtools::{DevtoolsAlife, DevtoolsAlifeRequest, DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::ObjectId;
use xrf_game_presentation::{GameCameraManager, GameConsole, GameFrameTimes};
use xrf_game_server::fixtures::fixture_alife_history::{histories, switched};
use xrf_game_server::{GameAlifeEventKindReading, GameAlifeEventReading, GameEventHistories};
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{CommandCount, hooked_state, start_loop};

use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_alife_panel::GameAlifePanel;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::read::status::game_status_shown::GameStatusShown;
use crate::tests::fixtures::{ReadsFixture, console, create_lent, run_line, wait_line};

fn never_shown() -> GameStatusShown {
  panic!("an events read assembled the status's presentation")
}

fn read_events(
  history: Option<&GameEventHistories>,
  after_tick: Option<u64>,
  rows: Option<u64>,
) -> Result<Value, String> {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  match ReadsFixture::default().read(
    "events",
    json!({ "after_tick": after_tick, "rows": rows }),
    &GamePanelContext {
      histories: history,
      ..create_lent(&store, &frame_times)
    },
    never_shown,
  ) {
    GameReadReply::Now(answer) => answer,
    GameReadReply::Later(_) => panic!("an events read answers at once: the history is presentation's"),
  }
}

#[test]
fn answers_the_bridges_events_read_as_json_each_kind_with_its_own_fields() {
  let history: GameEventHistories = histories();
  let read: Value = read_events(Some(&history), Some(10), Some(1)).expect("an events reading");

  assert_eq!(
    read,
    json!({
      "events": [{ "tick": 30, "objectId": 4, "kind": "switched", "direction": "online" }],
      "dropped": 0,
      "oldestTick": 10,
      "newestTick": 30,
      "restores": 0,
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

  // The panel's default count, with every field present while the history is empty.
  let all: Value = read_events(Some(&history), None, None).expect("an events reading");

  assert_eq!(all["events"].as_array().map(Vec::len), Some(4));

  let empty: Value = read_events(Some(&GameEventHistories::default()), None, None).expect("an events reading");

  assert_eq!(
    empty,
    json!({ "events": [], "dropped": 0, "oldestTick": null, "newestTick": null, "restores": 0, "moreMatched": 0 })
  );
  assert_eq!(
    read_events(None, None, None),
    Err(String::from(
      "No game runs: wait for the one opening, or start one with 'start'"
    ))
  );
}

fn fill(panel: &mut GameAlifePanel, history: Option<&GameEventHistories>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameLoadedSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    histories: history,
    ..create_lent(&store, &frame_times)
  });
}

#[test]
fn fills_the_panels_events_the_newest_first_a_row_clicked_inspecting_its_object() {
  let mut history: GameEventHistories = histories();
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
    panel.take_requests(),
    [GamePanelRequest::Console(String::from("inspect 3"))],
    "the object of the second newest; a row the table lacks asks nothing"
  );

  // Without a new event the rows stay as they were.
  panel.get_view_mut().get_alife_mut().events = DevtoolsTable::new(vec![DevtoolsTableColumn::number("tick")]);
  fill(&mut panel, Some(&history));

  assert!(panel.get_view_mut().get_alife_mut().events.is_empty());

  history.alife.keep(40, switched(6, AlifeSwitchDirection::Offline));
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
    hooked_state(),
    LoopSession {
      observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
      ..LoopSession::default()
    },
  );
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut console: GameConsole = console();

  for line in ["alife events", "alife events 3", "hooks"] {
    let answer: ConsoleAnswer = wait_line(&mut run_line(&mut console, Some(&game), &camera_manager, line));

    assert!(!answer.is_failed, "{line}: {answer:?}");
  }

  read_events(Some(&histories()), Some(0), None).expect("an events reading");

  let tick: u64 = game.get_snapshots().get_latest().map_or(0, |latest| latest.tick);
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  // Run a few ticks, so a command sent by the read would have been taken.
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

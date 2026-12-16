//! The game's own facts the wire restates for the bridge, held equal here: the game names no wire, so a fact changed on
//! one side alone fails here rather than leaving the bridge refusing what the game takes, or the reverse.

use std::sync::Arc;

use xrf_game_console::ConsoleAnswer;
use xrf_game_presentation::{GameCameraManager, GameConsole, GameWindowInput};
use xrf_game_server::{GameAlifeEventsReading, GameFindRead, GameFlowStage};
use xrf_game_wire::{GameLaunch, GameReadSubject, GameWaitFlow};

use crate::control::game_wait_goal::GameWaitGoal;
use crate::tests::fixtures::{console, run_line, wait_line};

#[test]
fn logs_window_input_switched_under_the_bridges_session_target() {
  assert_eq!(GameWindowInput::LOG_TARGET, GameLaunch::LOG_TARGET);
}

#[test]
fn bounds_find_and_events_as_the_bridges_reads_do() {
  assert_eq!(GameFindRead::MOST_ROWS, GameReadSubject::MOST_ROWS);
  assert_eq!(GameFindRead::MOST_TEXT_CHARS, GameReadSubject::MOST_TEXT_CHARS);
  assert_eq!(GameAlifeEventsReading::MOST_ROWS, GameReadSubject::MOST_ROWS);
}

#[test]
fn refuses_a_missing_text_and_a_count_the_bridge_refuses_too_in_the_lines_words() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let many: GameReadSubject = GameReadSubject::Find {
    text: String::from("stalker"),
    rows: Some(GameReadSubject::MOST_ROWS + 1),
  };

  assert!(many.check().is_some(), "the bridge refuses the count");

  for (line, refusal) in [
    ("find", "find needs its text: find <text> [count]"),
    ("find stalker 201", "count is 201, past its bounds 0 to 200"),
  ] {
    assert_eq!(
      wait_line(&mut run_line(&mut console, None, &camera_manager, line)),
      ConsoleAnswer::fail(refusal),
      "{line}"
    );
  }

  assert!(wait_line(&mut run_line(&mut console, None, &camera_manager, "find stalker many")).is_failed);
  assert!(
    wait_line(&mut run_line(
      &mut console,
      None,
      &camera_manager,
      "find stalker 5 more"
    ))
    .is_failed
  );
}

#[test]
fn waits_for_the_flow_stage_the_wire_names_by_its_own_name() {
  for (flow, stage) in [
    (GameWaitFlow::Menu, GameFlowStage::Menu),
    (GameWaitFlow::Loading, GameFlowStage::Loading),
    (GameWaitFlow::Playing, GameFlowStage::Playing),
  ] {
    assert_eq!(GameWaitGoal::read_flow(flow), stage);
    assert_eq!(
      serde_json::to_value(flow).expect("a flow as JSON"),
      stage.get_name(),
      "the wire writes the stage's name"
    );
  }
}

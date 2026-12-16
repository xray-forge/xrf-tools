//! The game's own facts the wire restates for the bridge, held equal here: the game names no wire, so a fact changed on
//! one side alone fails here rather than leaving the bridge refusing what the game takes, or the reverse.

use std::sync::Arc;

use xrf_game_console::ConsoleAnswer;
use xrf_game_presentation::{GameCameraManager, GameConsole, GameWindowInput};
use xrf_game_server::GameFlowStage;
use xrf_game_wire::{GameLaunch, GameWaitFlow};

use crate::control::game_wait_goal::GameWaitGoal;
use crate::tests::fixtures::{console, run_line, wait_line};

#[test]
fn logs_window_input_switched_under_the_bridges_session_target() {
  assert_eq!(GameWindowInput::LOG_TARGET, GameLaunch::LOG_TARGET);
}

#[test]
fn refuses_a_finds_missing_text_and_a_count_past_its_bound_in_the_lines_words() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());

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

//! The game's own facts the wire restates for the bridge, held equal here: the game names no wire, so a fact changed on
//! one side alone fails here rather than leaving the bridge refusing what the game takes, or the reverse.

use xrf_game_wire::{GameLaunch, GameReadSubject, GameWaitFlow};

use crate::input::game_window_input::GameWindowInput;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::find::game_find_read::GameFindRead;
use crate::run::game_flow_stage::GameFlowStage;
use crate::tools::control::game_wait_goal::GameWaitGoal;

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

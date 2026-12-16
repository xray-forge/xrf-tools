use std::sync::Arc;

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{LEVEL, record, start_loop, state};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::fixtures::fixture_console::{run_line, wait_line};
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

#[test]
fn answers_the_console_a_row_a_line_from_the_running_game() {
  let mut state: GameState = state();
  let artefact: ObjectId = state
    .world
    .objects
    .create(
      ObjectRecord {
        section: String::from("af_medusa"),
        ..record(
          String::from("medusa_on_the_bridge"),
          ClsId::Artefact,
          Vec3::new(30.0, 0.0, 0.0),
          900,
        )
      },
      Some(LEVEL),
    )
    .expect("a slot");
  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let answer: ConsoleAnswer = wait_line(&mut run_line(
    &mut console(),
    Some(&game),
    &camera_manager,
    "find medusa",
  ));

  assert_eq!(
    answer,
    ConsoleAnswer::succeed(vec![format!(
      "{artefact} medusa_on_the_bridge: af_medusa, class ARTEFACT, 30.0 m off"
    )])
  );
}

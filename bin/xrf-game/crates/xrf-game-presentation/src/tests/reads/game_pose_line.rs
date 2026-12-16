use std::sync::Arc;

use serde_json::{Value, json};
use xrf_game_command::{CommandDeclaration, CommandRefusal, CommandSignature, CommandValues};
use xrf_game_console::ConsoleAnswer;
use xrf_game_server::fixtures::fixture_server::wait_line;

use crate::console::commands::camera::game_camera_pose::GameCameraPose;
use crate::console::commands::camera::game_camera_pose_command::GameCameraPoseCommand;
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::run_line;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

/// Reads `words` after `camera pose` against its declaration into the pose it stands.
fn read_pose(words: &str) -> Result<GameCameraPose, CommandRefusal> {
  let values: CommandValues = CommandValues::read_words(&GameCameraPoseCommand::signature(), words)?;

  GameCameraPoseCommand::read_arguments(&values).map(GameCameraPose::from)
}

#[test]
fn reads_every_form_of_the_line() {
  let pose = |position: [f32; 3], target: Option<[f32; 3]>, is_free: bool| GameCameraPose {
    position,
    target,
    is_free,
    is_covered: false,
  };

  assert_eq!(read_pose("1 2 3"), Ok(pose([1.0, 2.0, 3.0], None, false)));
  assert_eq!(
    read_pose(" 1 2 3  4 5 6 "),
    Ok(pose([1.0, 2.0, 3.0], Some([4.0, 5.0, 6.0]), false))
  );
  assert_eq!(read_pose("1 2 3 free"), Ok(pose([1.0, 2.0, 3.0], None, true)));
  assert_eq!(
    read_pose("-1.5 2e2 3 4 5 6 free"),
    Ok(pose([-1.5, 200.0, 3.0], Some([4.0, 5.0, 6.0]), true))
  );
  assert_eq!(
    read_pose("1 2 3 4 5 6 free fade"),
    Ok(GameCameraPose {
      is_covered: true,
      ..pose([1.0, 2.0, 3.0], Some([4.0, 5.0, 6.0]), true)
    })
  );
  assert_eq!(
    read_pose("1 2 3 fade"),
    Ok(GameCameraPose {
      is_covered: true,
      ..pose([1.0, 2.0, 3.0], None, false)
    })
  );

  for refused in [
    "",
    "free",
    "1 2",
    "1 2 3 4",
    "1 2 3 4 5 6 7",
    "a b c",
    "1 2 3 actor",
    "1 2 free 3",
    "1 2 3 fade free",
    "fade",
  ] {
    assert!(read_pose(refused).is_err(), "'{refused}'");
  }
}

#[test]
fn refuses_a_line_past_its_bounds_in_the_words_it_refuses_the_bridges_call_in() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  // A call's values are read against the signature the console finds by the command's name, as the game takes them.
  let signature: CommandSignature = console
    .find_signature("camera pose")
    .expect("camera pose is registered");
  let check = |values: Value| {
    CommandValues::read_json(&signature, &values)
      .err()
      .map(|refusal| refusal.to_string())
  };

  for (line, values, refusal) in [
    (
      "camera pose 0 1e30 0",
      Some(json!({ "position": [0, 1e30, 0] })),
      "position is 1e30, past its bounds -100000 to 100000",
    ),
    (
      "camera pose -200000 0 0",
      Some(json!({ "position": [-200_000, 0, 0] })),
      "position is -200000, past its bounds -100000 to 100000",
    ),
    (
      "camera pose 0 0 0 1 2 300000 free",
      Some(json!({ "position": [0, 0, 0], "target": [1, 2, 300_000], "free": true })),
      "target is 300000, past its bounds -100000 to 100000",
    ),
    // JSON holds no number that is not finite: a line's alone.
    (
      "camera pose 0 0 0 0 NaN 0 free",
      None,
      "target is a finite number, not 'NaN'",
    ),
    (
      "camera pose 0 0 0 inf 0 0",
      None,
      "target is a finite number, not 'inf'",
    ),
  ] {
    assert_eq!(
      wait_line(&mut run_line(&mut console, None, &camera_manager, line)),
      ConsoleAnswer::fail(refusal),
      "{line}"
    );

    if let Some(values) = values {
      assert_eq!(check(values).as_deref(), Some(refusal), "{line}");
    }
  }
}

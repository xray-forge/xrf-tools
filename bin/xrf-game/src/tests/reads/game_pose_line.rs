use std::sync::Arc;

use serde_json::{Value, json};
use xrf_game_command::{CommandDeclaration, CommandRefusal, CommandValues};
use xrf_game_console::ConsoleAnswer;
use xrf_game_wire::{GameCameraPoseCommand, GameRequestKind};

use crate::console::game_console::GameConsole;
use crate::tests::fixtures::{console, run_line, wait_line};
use crate::tools::control::game_control_pose::GameControlPose;
use crate::view::game_camera_manager::GameCameraManager;

/// Reads `words` after `camera pose` against its declaration into the pose it stands.
fn read_pose(words: &str) -> Result<GameControlPose, CommandRefusal> {
  let values: CommandValues = CommandValues::read_words(&GameCameraPoseCommand::signature(), words)?;

  GameCameraPoseCommand::read_arguments(&values).map(GameControlPose::from)
}

#[test]
fn reads_every_form_of_the_line() {
  let pose = |position: [f32; 3], target: Option<[f32; 3]>, is_free: bool| GameControlPose {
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
    Ok(GameControlPose {
      is_covered: true,
      ..pose([1.0, 2.0, 3.0], Some([4.0, 5.0, 6.0]), true)
    })
  );
  assert_eq!(
    read_pose("1 2 3 fade"),
    Ok(GameControlPose {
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
fn refuses_a_line_past_its_bounds_in_the_words_the_bridge_refuses_its_call_in() {
  let mut console: GameConsole = console();
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let check = |values: Value| {
    GameRequestKind::Command {
      name: String::from("camera pose"),
      values,
    }
    .check()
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

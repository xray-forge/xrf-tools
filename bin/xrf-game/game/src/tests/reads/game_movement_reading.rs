use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_loop::{LoopFrame, LoopStepper};
use xrf_game_movement::{
  FlyMode, MovementAction, MovementCamera, MovementCommand, MovementInput, MovementInputKind, WalkMode,
};
use xrf_math::glam::Vec3;

use crate::read::movement::game_movement_reading::GameMovementReading;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{state, walking_state};

/// Creates the command for `action` pressed or released.
fn press(action: MovementAction, is_pressed: bool) -> GameCommand {
  GameCommand::Movement(MovementCommand::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

/// Steps `state` `ticks` times, the first taking `commands`.
fn stepped(state: GameState, commands: Vec<GameCommand>, ticks: u32) -> LoopStepper<GameState> {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), state);

  stepper.step(commands).expect("a step");

  for _ in 1..ticks {
    stepper.step([]).expect("a step");
  }

  stepper
}

/// Steps the next tick with `commands` and returns its reading against the frame before it.
fn read_next(stepper: &mut LoopStepper<GameState>, commands: Vec<GameCommand>) -> GameMovementReading {
  let previous: LoopFrame<GameFrame> = stepper.get_frame();

  stepper.step(commands).expect("a step");

  GameMovementReading::of(&stepper.get_frame(), &previous)
}

#[test]
fn reads_a_walking_actor_standing_still_on_the_ground_at_no_speed() {
  let reading: GameMovementReading = read_next(&mut stepped(walking_state(), Vec::new(), 100), Vec::new());

  assert_eq!(reading.mode, "walk");
  assert!(!reading.is_noclip);
  assert_eq!(reading.stance, Some("standing"));
  assert_eq!(reading.gait, Some("run"));
  assert_eq!(reading.is_on_ground, Some(true));
  assert!(reading.speed_m_per_s.is_some_and(|speed| speed < 1.0e-3), "{reading:?}");
  assert!(reading.speed_absent.is_none());
  assert!(reading.held.is_empty());
}

#[test]
fn reads_a_walking_actor_running_forward_at_its_run_speed() {
  let mut stepper: LoopStepper<GameState> = stepped(walking_state(), vec![press(MovementAction::Forward, true)], 200);
  let reading: GameMovementReading = read_next(&mut stepper, Vec::new());
  let walk: WalkMode = WalkMode::default();
  let run: f32 = walk.get_speed(walk.run);

  assert_eq!(reading.held, [MovementAction::Forward]);
  assert_eq!(reading.gait, Some("run"));
  assert!(
    reading.speed_m_per_s.is_some_and(|speed| (speed - run).abs() < 0.05),
    "{reading:?} against {run} m/s"
  );
}

#[test]
fn reads_a_crouching_actor() {
  let mut stepper: LoopStepper<GameState> = stepped(walking_state(), Vec::new(), 50);
  let reading: GameMovementReading = read_next(
    stepped_on(&mut stepper, vec![press(MovementAction::Down, true)], 50),
    Vec::new(),
  );

  assert_eq!(reading.stance, Some("crouching"));
  assert_eq!(reading.gait, Some("crouch"));
  assert_eq!(reading.held, [MovementAction::Down]);
  assert_eq!(reading.is_on_ground, Some(true));
}

/// Steps `stepper` `ticks` more times, the first taking `commands`.
fn stepped_on(
  stepper: &mut LoopStepper<GameState>,
  commands: Vec<GameCommand>,
  ticks: u32,
) -> &mut LoopStepper<GameState> {
  stepper.step(commands).expect("a step");

  for _ in 1..ticks {
    stepper.step([]).expect("a step");
  }

  stepper
}

#[test]
fn reads_flight_as_noclip_with_no_stance_gait_or_ground() {
  let mut stepper: LoopStepper<GameState> = stepped(state(), vec![press(MovementAction::Forward, true)], 10);
  let reading: GameMovementReading = read_next(&mut stepper, Vec::new());

  assert_eq!(reading.mode, "fly");
  assert!(reading.is_noclip);
  assert_eq!((reading.stance, reading.gait, reading.is_on_ground), (None, None, None));
  assert!(
    reading
      .speed_m_per_s
      .is_some_and(|speed| (speed - FlyMode::default().speed).abs() < 1.0e-3),
    "{reading:?}"
  );

  // The noclip toggle from walking flies.
  let mut walking: LoopStepper<GameState> = stepped(walking_state(), Vec::new(), 10);
  let toggled: GameMovementReading = read_next(&mut walking, vec![GameCommand::Movement(MovementCommand::ToggleMode)]);

  assert_eq!(toggled.mode, "fly");
  assert!(toggled.is_noclip && toggled.stance.is_none());
}

#[test]
fn says_why_no_speed_is_read_from_one_frame_or_across_a_pose() {
  let mut stepper: LoopStepper<GameState> = stepped(state(), Vec::new(), 3);
  let latest: LoopFrame<GameFrame> = stepper.get_frame();
  let alone: GameMovementReading = GameMovementReading::of(&latest, &latest);

  assert_eq!(alone.speed_m_per_s, None);
  assert_eq!(alone.speed_absent, Some(GameMovementReading::ONE_FRAME));

  let posed: GameMovementReading = read_next(
    &mut stepper,
    vec![GameCommand::Movement(MovementCommand::SetCamera(
      MovementCamera::looking_at(Vec3::new(500.0, 0.0, 0.0), Vec3::new(500.0, 0.0, 1.0)),
    ))],
  );

  assert_eq!(posed.speed_m_per_s, None);
  assert_eq!(posed.speed_absent, Some(GameMovementReading::TELEPORTED));
}

#[test]
fn writes_every_field_in_camel_case_null_where_it_does_not_apply() {
  let flying: Value = serde_json::to_value(read_next(&mut stepped(state(), Vec::new(), 3), Vec::new())).expect("JSON");
  let walking: Value =
    serde_json::to_value(read_next(&mut stepped(walking_state(), Vec::new(), 3), Vec::new())).expect("JSON");
  let keys = |value: &Value| -> Vec<String> { value.as_object().expect("an object").keys().cloned().collect() };

  assert_eq!(
    keys(&flying),
    [
      "gait",
      "held",
      "isNoclip",
      "isOnGround",
      "mode",
      "speedAbsent",
      "speedMPerS",
      "stance"
    ]
  );
  assert_eq!(keys(&flying), keys(&walking));
  assert_eq!(flying["held"], json!([]), "a list is present though empty");
  assert!(flying["stance"].is_null() && flying["gait"].is_null() && flying["isOnGround"].is_null());
  assert_eq!(flying["speedMPerS"], 0.0);
  assert_eq!(walking["stance"], "standing");
}

//! Actions run by a command between ticks as rules and scripts run them within one.

use std::f32::consts::FRAC_PI_2;

use xrf_game_contract::{CreatureIntent, CreatureRequests, MovementHeading};
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  CreatureError, GameAction, GameActionCommand, GameActionError, GameObjectApi, KnockDownAction, LaunchAction,
  VelocitySpace,
};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::state::game_state::GameState;

fn shooter() -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);

  (game, stalker)
}

fn requests(game: &GameState, id: ObjectId) -> Option<CreatureRequests> {
  game.world.stores.requests.get(id).cloned()
}

#[test]
fn asks_the_same_of_a_creature_by_a_command_as_by_a_script() {
  let velocity: Vec3 = Vec3::new(0.1, 4.7, -2.3);
  let (mut scripted, stalker): (GameState, ObjectId) = shooter();
  let mut api: GameObjectApi<'_> = scripted.open_scripts(0);

  for space in [VelocitySpace::World, VelocitySpace::Local] {
    assert_eq!(LaunchAction { velocity, space }.run(&mut api, stalker), Ok(()));
    assert_eq!(KnockDownAction { velocity, space }.run(&mut api, stalker), Ok(()));
  }

  api.close();

  let (mut commanded, _): (GameState, ObjectId) = shooter();

  for space in ["world", "local"] {
    for action in ["launch", "knock_down"] {
      let command: GameActionCommand = GameActionCommand::new(action, Some(stalker.get_raw()))
        .with_parameter("velocity", "0.1, 4.7, -2.3")
        .with_parameter("space", space);

      assert_eq!(commanded.run_action(&command), Ok(()));
    }
  }

  assert!(requests(&scripted, stalker).is_some());
  assert_eq!(requests(&scripted, stalker), requests(&commanded, stalker));
}

#[test]
fn turns_a_local_velocity_to_the_creature_s_facing_and_adds_each_launch() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();
  let mut place = game.world.objects.get_place(stalker).expect("a place");

  // A record's angle has the opposite sign, so it faces `+x`.
  place.direction.y = -FRAC_PI_2;
  game.world.objects.move_to(stalker, place);

  let command: GameActionCommand = GameActionCommand::new("launch", Some(stalker.get_raw()))
    .with_parameter("velocity", "1, 2, 3")
    .with_parameter("space", "local");

  game.run_action(&command).expect("a launch");

  // An intent faces before a record does.
  let intent: CreatureIntent = CreatureIntent {
    heading: MovementHeading::of(Vec3::NEG_Z),
    ..CreatureIntent::default()
  };

  game.world.stores.intents.insert(stalker, intent, 0);
  game.run_action(&command).expect("a launch");

  let launch: Vec3 = requests(&game, stalker)
    .and_then(|asked| asked.launch)
    .expect("a launch");

  assert!(
    launch.abs_diff_eq(Vec3::new(3.0 - 1.0, 2.0 + 2.0, -1.0 - 3.0), 1e-5),
    "{launch}"
  );
}

#[test]
fn refuses_a_malformed_command_and_requests_nothing() {
  let (mut game, stalker): (GameState, ObjectId) = shooter();
  let raw: Option<u64> = Some(stalker.get_raw());
  let mut refuse =
    |command: GameActionCommand| -> String { game.run_action(&command).expect_err("a refusal").to_string() };

  assert_eq!(
    refuse(GameActionCommand::new("lanch", raw)),
    "no action is named 'lanch'; did you mean 'launch'?"
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger", None)),
    GameActionError::MissingObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("add_fact", raw)),
    GameActionError::UnexpectedObject.to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("stagger", raw)),
    GameActionError::Creature(CreatureError::NeverStaggers {
      object: stalker.get_raw()
    })
    .to_string()
  );
  assert_eq!(
    refuse(GameActionCommand::new("launch", raw).with_parameter("velocity", "0, 51, 0")),
    "'velocity' is 0, 51, 0, and takes a number from -50 to 50 metres a second"
  );
  assert!(refuse(GameActionCommand::new("launch", raw)).contains("velocity"));
  assert!(refuse(GameActionCommand::new("stagger", raw).with_parameter("force", "1")).contains("force"));
  assert_eq!(requests(&game, stalker), None);
}

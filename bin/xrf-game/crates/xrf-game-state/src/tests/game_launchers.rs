//! Launchers: a round leaves as an object of the level, which flies, is drawn and explodes as its entity says.

use std::sync::Arc;

use xrf_game_contract::WeaponCommand;
use xrf_game_loop::LoopState;
use xrf_game_movement::{MovementCamera, MovementMode, WalkMode, WalkStance};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, arm, armed_walking_state, read_weapon_configs};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{player_control, player_id, static_data_mut};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_control::GameControl;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_projectile::GameProjectile;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Point of the floor that the player looks at.
const TARGET: Vec3 = Vec3::new(0.0, 0.0, 15.0);

const ROUND: &str = "\
[entity.round]\nprojectile = round\nexplosion = round\n\
[projectile.round]\nvisual = weapons\\round\nradius = 0.05\nis_facing_flight = true\nfuse.on_contact = true\n\
[explosion.round.blast]\nradius = 4\npower = 1\nimpulse = 1\ndamage_type = explosion\n";

/// Creates a game whose player holds the rifle, loaded with two rounds that launch [`ROUND`] at 20 metres a second.
fn launching_state() -> GameState {
  let mut state: GameState = armed_walking_state();
  let eye: Vec3 = Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);
  let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{ROUND}"));
  let weapons: String = RIFLE_DEFINITIONS
    .replacen(
      "[ammo.ammo_5_45x39_fmj]\ndamage_type = bullet",
      "[ammo.ammo_5_45x39_fmj]\nprojectile = round",
      1,
    )
    .replacen(
      "gun.bullet.speed = 900",
      "gun.launch.speed = 20\ngun.launch.is_drop_compensated = true\ngun.bullet.speed = 900",
      1,
    );
  let data = static_data_mut(&mut state);

  data.weapons = Arc::new(read_weapon_configs(&format!("{ROUND}{weapons}")));
  data.damage_types = definitions.damage_types;
  data.explosions = definitions.explosions;
  data.projectiles = definitions.projectiles;
  state.world.stores = GameStores::of_player(player_id(), MovementCamera::looking_at(eye, TARGET), MovementMode::Walk);
  arm(&mut state, (player_id(), 2));

  state
}

fn pull(stepper: &mut SyncTestStepper) -> Vec<GameEvent> {
  let press = |is_down: bool| player_control(GameControl::Weapon(WeaponCommand::Fire { is_down }));

  stepper.run([press(true), press(false)], 2)
}

fn list_projectiles(stepper: &SyncTestStepper) -> Vec<ObjectId> {
  stepper
    .get_state()
    .world
    .stores
    .projectiles
    .iter()
    .map(|(id, _)| id)
    .collect()
}

/// Flies the one projectile to its end and returns its last place.
fn fly(stepper: &mut SyncTestStepper) -> Vec3 {
  let id: ObjectId = list_projectiles(stepper)[0];
  let mut last: Vec3 = Vec3::ZERO;

  for _ in 0..180 {
    let Some(shown) = stepper.get_state().find_projectile(id, stepper.get_time()) else {
      return last;
    };

    last = shown.position;
    stepper.step([]);
  }

  panic!("it never ended, at {last}");
}

#[test]
fn a_launched_round_is_an_object_of_the_level_owned_by_who_fired_it() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(launching_state);

  stepper.run([], 60);

  let events: Vec<GameEvent> = pull(&mut stepper);
  let id: ObjectId = list_projectiles(&stepper)[0];
  let state: &GameState = stepper.get_state();
  let record: &ObjectRecord = state.world.objects.get_records().get(id).expect("a record");
  let shown: GameProjectile = state.find_projectile(id, stepper.get_time()).expect("in flight");

  assert_eq!(record.entity, EntityName::new("round"));
  assert!(record.is_level_scoped);
  assert_eq!(record.switching, ObjectSwitching::AlwaysOnline);
  assert_eq!(shown.owner, player_id());

  let frame: GameFrame = state.get_frame();
  let [flight] = &frame.flights[..] else {
    panic!("one flight, not {:?}", frame.flights);
  };

  assert_eq!((flight.id, &flight.entity), (id, &record.entity));
  assert_eq!(
    flight.weapon,
    frame.hand.as_ref().map(|hand| hand.hand.item),
    "the frame tells what launched it"
  );
  assert!(!flight.is_burning, "it has no engine");
  assert!((flight.velocity.length() - 20.0).abs() < 1.0, "{flight:?}");
  assert_eq!(
    state
      .world
      .objects
      .get_visuals()
      .get(id)
      .map(|visual| visual.name.to_string()),
    Some(String::from("weapons\\round")),
    "it is drawn as its projectile says"
  );
  assert!(
    !events.iter().any(|event| matches!(event, GameEvent::Shot(_))),
    "no bullet leaves"
  );

  fly(&mut stepper);
  assert!(stepper.get_state().world.objects.get_records().get(id).is_none());
  assert_eq!(list_projectiles(&stepper), []);
}

#[test]
fn an_aimed_round_comes_down_where_the_player_looks_and_one_from_the_hip_falls_short() {
  let find_end = |is_aimed: bool| -> Vec3 {
    let mut stepper: SyncTestStepper = SyncTestStepper::new(launching_state);

    stepper.run([], 60);
    stepper.run(
      [player_control(GameControl::Weapon(WeaponCommand::Aim {
        is_down: is_aimed,
      }))],
      30,
    );
    pull(&mut stepper);

    fly(&mut stepper)
  };
  let (from_the_hip, aimed): (Vec3, Vec3) = (find_end(false), find_end(true));

  assert!(from_the_hip.z < 12.0, "{from_the_hip}");
  assert!((aimed.z - TARGET.z).abs() < 0.6, "{aimed}");
}

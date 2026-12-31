//! Thrown projectiles: they fly from the player's eye as objects of the level, explode, set each other off, and are
//! nobody's to take.

use std::sync::Arc;

use xrf_game_ballistics::Projectile;
use xrf_game_inventory::{InventoryCommand, InventoryRefusal};
use xrf_game_loop::{LoopOutcome, LoopState};
use xrf_game_movement::{MovementCamera, MovementMode, WalkMode, WalkStance};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectRecord, ObjectSwitching};
use xrf_game_script::{GameActionError, SpawnError};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, read_definitions};
use crate::fixtures::fixture_states::{
  explode, patrol_state, player_control, player_id, run_action, set_fact, static_data_mut, walker_id, walking_state,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_error::GameError;
use crate::state::game_pose::GamePose;
use crate::state::game_projectile::GameProjectile;
use crate::state::game_projectile_stage::GameProjectileStage;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Within the mesh.
const PLAYER: Vec3 = Vec3::new(0.0, 0.0, 30.0);

const DEFINITIONS: &str = "\
[entity.actor]\ncreature = actor\ninventory = actor\n[creature_inventory.actor]\nmax_weight = 50\n\
[creature.actor]\ntype = actor\nbody = stalker\n[creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\n\
[entity.grenade]\nitem = grenade\nprojectile = grenade\nexplosion = grenade\n\
[item.grenade]\ntype = grenade\nvisual = weapons\\f1.ogf\nweight = 0.3\ncost = 1\n\
[projectile.grenade]\nradius = 0.05\ndetonation_power = 0.5\nfuse.time = 1\n\
[explosion.grenade.blast]\nradius = 6\npower = 0.1\nimpulse = 1500\nup_throw = 1\ndamage_type = explosion\n\
[entity.charge]\nprojectile = charge\nexplosion = gas\n[projectile.charge]\nradius = 0.05\nfuse.time = 0.5\n\
[entity.gas]\nexplosion = gas\n[explosion.gas.blast]\nradius = 6\npower = 2\nimpulse = 1\ndamage_type = explosion\n";

fn throwing_state() -> GameState {
  let mut state: GameState = patrol_state();
  let eye: Vec3 = PLAYER + Vec3::Y * WalkMode::default().get_eye_height(WalkStance::Standing);

  state.level.physics = walking_state().level.physics;
  state.world.stores = GameStores::of_player(
    player_id(),
    MovementCamera::looking_at(eye, eye + Vec3::Z),
    MovementMode::Walk,
  );

  let definitions: GameDefinitions = read_definitions(&format!("{DAMAGE_TYPES}{DEFINITIONS}"));
  let data = static_data_mut(&mut state);

  data.damage_types = definitions.damage_types;
  data.creature_shapes = definitions.creatures.shapes;
  data.items = Arc::clone(&definitions.items);
  data.explosions = Arc::clone(&definitions.explosions);
  data.projectiles = Arc::clone(&definitions.projectiles);
  data.facts = Arc::clone(&definitions.facts);
  state
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  state
}

fn throw(entity: &str, speed: f32) -> GameCommand {
  run_action("throw", None, &[("projectile", entity), ("speed", &speed.to_string())])
}

#[test]
fn an_explosion_is_dealt_by_the_attacker_it_names_or_else_by_the_player() {
  let mut state: GameState = throwing_state();
  let explosion = [("explosive", "gas"), ("position", "0, 0, 20")];
  let attacker: String = walker_id().to_string();
  let named: Vec<(&str, &str)> = [explosion.as_slice(), &[("attacker", &attacker)]].concat();

  assert_eq!(state.apply(run_action("explode", None, &named)), LoopOutcome::Taken);
  assert_eq!(state.apply(run_action("explode", None, &explosion)), LoopOutcome::Taken);

  let owners: Vec<ObjectId> = state.world.stores.explosions.iter().map(|it| it.owner).collect();

  assert_eq!(owners, [walker_id(), player_id()]);
}

#[test]
fn a_grenade_a_rule_throws_burns_its_fuse_from_the_next_tick() {
  let find_thrown = |command: GameCommand| -> u64 {
    let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
      let mut state: GameState = throwing_state();
      let definitions: GameDefinitions = read_definitions(
        "[entity.grenade]\nprojectile = grenade\n[projectile.grenade]\nradius = 0.05\nfuse.time = 1\n[fact.alarm]\n\
         [rule.trap]\nif = alarm\ndo.1 = { action = throw, projectile = grenade }\n",
      );
      let data = static_data_mut(&mut state);

      data.facts = definitions.facts;
      data.events = definitions.events;
      data.world_rules = definitions.rules;

      state
    });

    stepper.step([command]);

    let id: ObjectId = thrown(&stepper)[0];

    stepper
      .get_state()
      .world
      .stores
      .projectiles
      .get(id)
      .expect("in flight")
      .thrown
  };

  assert_eq!(
    find_thrown(set_fact("alarm", None)),
    find_thrown(throw("grenade", 5.0)) + 1
  );
}

fn thrown(stepper: &SyncTestStepper) -> Vec<ObjectId> {
  let projectiles = &stepper.get_state().world.stores.projectiles;

  projectiles.iter().map(|(id, _): (ObjectId, &Projectile)| id).collect()
}

#[test]
fn a_thrown_grenade_is_an_object_of_the_level_that_flies_from_the_eye_and_explodes_once() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

  stepper.step([]);
  stepper.step([throw("grenade", 5.0)]);

  let id: ObjectId = thrown(&stepper)[0];
  let record: ObjectRecord = stepper
    .get_state()
    .world
    .objects
    .get_records()
    .get(id)
    .cloned()
    .expect("a record");

  assert!(record.is_level_scoped);
  assert_eq!(record.switching, ObjectSwitching::AlwaysOnline);
  assert!(stepper.get_state().world.objects.is_online(id));

  stepper.run([], 30);

  let shown: GameProjectile = stepper
    .get_state()
    .find_projectile(id, stepper.get_time())
    .expect("in flight");

  assert_eq!((shown.owner, shown.stage), (player_id(), GameProjectileStage::Flying));
  assert!((31.0..32.0).contains(&shown.position.z), "{shown:?}");

  let state: &GameState = stepper.get_state();
  let pose: GamePose = state
    .get_frame()
    .poses
    .iter()
    .find(|pose| pose.id == id)
    .cloned()
    .expect("a pose");

  assert!(pose.is_moving);
  assert_eq!(
    pose.visual,
    state.world.objects.get_visuals().get(id).map(|it| Arc::clone(&it.name))
  );
  assert!(pose.visual.is_some(), "it is drawn in its item's visual");

  stepper.run([], 120);

  let player: Vec3 = stepper
    .get_state()
    .world
    .objects
    .get_place(player_id())
    .expect("a place")
    .position;

  assert!(
    player.z < PLAYER.z - 0.3,
    "it throws back whoever threw it too near: {player}"
  );
  assert_eq!(thrown(&stepper), []);
  assert!(stepper.get_state().world.objects.get_records().get(id).is_none());
}

#[test]
fn a_strong_blast_sets_off_a_grenade_and_a_weak_one_does_not() {
  let blast = |entity: &str| explode(entity, PLAYER + Vec3::new(0.0, 1.0, 3.0));
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

  stepper.step([]);
  stepper.step([throw("grenade", 5.0)]);
  stepper.run([blast("grenade")], 10);
  assert_eq!(thrown(&stepper).len(), 1, "a blast of 0.1 is too weak");

  stepper.run([blast("gas")], 2);
  assert_eq!(thrown(&stepper), []);
}

#[test]
fn a_thrown_charge_sets_off_a_grenade_beside_it() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

  stepper.step([]);
  stepper.step([throw("grenade", 5.0), throw("charge", 5.0)]);
  stepper.run([], 45);
  assert_eq!(thrown(&stepper).len(), 2);

  // The grenade's own fuse would end it half a second later.
  stepper.run([], 10);
  assert_eq!(thrown(&stepper), []);
}

#[test]
fn a_projectile_is_not_taken_and_what_is_none_is_not_thrown() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(throwing_state);

  stepper.step([]);
  stepper.step([throw("grenade", 0.0)]);

  let id: ObjectId = thrown(&stepper)[0];

  assert_eq!(
    stepper.step_refused(player_control(GameControl::Inventory(InventoryCommand::Take {
      item: id.get_raw()
    }))),
    GameError::Inventory(InventoryRefusal::CannotTake)
  );
  assert_eq!(
    stepper.step_refused(throw("gas", 5.0)),
    GameError::Action(GameActionError::Spawn(SpawnError::NotProjectile {
      entity: EntityName::new("gas")
    }))
  );

  for speed in [-1.0, 1e9] {
    assert!(matches!(
      stepper.step_refused(throw("grenade", speed)),
      GameError::Action(GameActionError::Parameters(_))
    ));
  }
}

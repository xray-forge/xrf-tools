//! Knocked-down creatures and the player fall, lie, get up and go on.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::{BodyRayHit, BulletTargets};
use xrf_game_contract::{ItemType, WeaponCommand};
use xrf_game_inventory::ItemDefinitions;
use xrf_game_movement::{Knockdown, MovementMode, Mover};
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId};
use xrf_game_script::{
  BinderUpdate, CreatureError, GameActionCommand, GameActionError, GameObjectApi, ScriptFunction, ScriptModule,
  ScriptValue,
};
use xrf_math::glam::{Mat4, Vec3};

use crate::fixtures::combat_fixtures::{arm, armed_walking_state};
use crate::fixtures::fixture_falls::{PLAYER, WALKER, creature_shapes, fall_state, fallen_stepper, knock_down};
use crate::fixtures::fixture_states::{
  PRIMARY_SLOT, create_item, edit_inventory, player_control, player_id, run_action, static_data_mut, walker_id,
  world_command,
};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::game_control::GameControl;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Ten seconds, the longest a creature is down here.
const MOST_TICKS: usize = 1000;

fn mode(stepper: &SyncTestStepper, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn down(stepper: &SyncTestStepper, id: ObjectId) -> Option<&Knockdown> {
  stepper.get_state().world.stores.knockdowns.get(id)
}

fn feet(state: &GameState, id: ObjectId) -> Vec3 {
  state.world.objects.get_place(id).expect("a place").position
}

fn step_until(stepper: &mut SyncTestStepper, is_done: impl Fn(&SyncTestStepper) -> bool) {
  for _ in 0..MOST_TICKS {
    if is_done(stepper) {
      return;
    }

    stepper.step([]);
  }

  panic!("not done in {MOST_TICKS} ticks");
}

fn is_lying(stepper: &SyncTestStepper, id: ObjectId) -> bool {
  down(stepper, id).is_some_and(|down| !down.is_falling() && !down.is_rising())
}

#[test]
fn a_creature_falls_lies_out_of_the_way_and_goes_on_from_where_it_got_up() {
  let mut stepper: SyncTestStepper = fallen_stepper();

  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));
  assert!(
    stepper
      .get_state()
      .world
      .stores
      .animation
      .motions
      .get(walker_id())
      .is_some()
  );

  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));
  stepper.step([]);

  let state: &GameState = stepper.get_state();

  assert!(
    state
      .level
      .obstacles
      .find(walker_id())
      .is_none_or(|entry| entry.obstacle.is_none())
  );
  assert!(feet(state, walker_id()).distance(WALKER) > 0.3);

  step_until(&mut stepper, |stepper| down(stepper, walker_id()).is_none());
  stepper.step([]);
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));
  assert!(
    stepper
      .get_state()
      .level
      .obstacles
      .find(walker_id())
      .is_some_and(|entry| entry.obstacle.is_some())
  );
}

#[test]
fn a_creature_asked_to_take_a_firearm_in_hand_does_so_only_once_it_is_up() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = fall_state();
    let rifle: EntityName = EntityName::new("wpn_ak74");

    static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new(
      [(rifle.clone(), create_item(ItemType::Firearm, PRIMARY_SLOT))],
      &AttributeRegistry::default(),
    ));

    let (mut inventory, objects) = edit_inventory(&mut game);

    let rifle: ObjectId = inventory.give(objects, walker_id(), &rifle).expect("given");
    let mut module: ScriptModule = ScriptModule::default();

    // Asks at every tick but the first, after which the creature falls.
    module.set_function(
      "arming_binder",
      ScriptFunction::Binder(
        Arc::new(move |api: &mut GameObjectApi<'_>, object: ObjectId, _: Duration| {
          if api.get_value(object, "seen").is_some() {
            api
              .request(object, |requests| requests.equip = Some(rifle))
              .expect("a creature");
          }

          api.set_value(object, "seen", ScriptValue::Bool(true));
        }) as Arc<BinderUpdate>,
      ),
    );
    game.hooks = ResolvedHooks::resolve(&module).expect("the script's hooks");
    assert!(game.open_scripts(0).bind(walker_id(), "arming_binder"));

    game
  });
  let is_armed = |stepper: &SyncTestStepper| {
    let game: &GameState = stepper.get_state();

    game
      .get_inventory()
      .get_active_item(&game.world.objects, walker_id())
      .is_some()
  };

  stepper.step([]);
  stepper.step([knock_down(walker_id())]);
  step_until(&mut stepper, |stepper| {
    let is_down: bool = down(stepper, walker_id()).is_some();

    assert!(!is_down || !is_armed(stepper));

    !is_down
  });
  step_until(&mut stepper, is_armed);
}

#[test]
fn bullets_meet_a_body_where_it_lies() {
  let mut stepper: SyncTestStepper = fallen_stepper();
  let bones = |stepper: &SyncTestStepper| stepper.get_state().find_fallen_bones(walker_id()).expect("bones");

  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let spine: Vec3 = bones(&stepper)[1].w_axis.truncate();
  let state: &GameState = stepper.get_state();
  let hits: Vec<BodyRayHit> =
    state
      .lend_bodies(state.progress.time.get_loop_time())
      .cast_ray(spine + Vec3::Y * 2.0, Vec3::NEG_Y * 3.0, None);

  assert!(spine.y < 0.5, "its spine lies: {spine}");
  assert!(hits.iter().any(|hit| hit.target.object == walker_id()), "{hits:?}");
}

#[test]
fn a_frame_carries_the_bones_of_those_down_alone_and_shares_those_that_lie() {
  let mut stepper: SyncTestStepper = fallen_stepper();
  let bones = |stepper: &SyncTestStepper, id: ObjectId| {
    stepper
      .get_frame()
      .state
      .poses
      .iter()
      .find(|pose| pose.id == id)
      .and_then(|pose| pose.bones.clone())
  };

  assert!(bones(&stepper, player_id()).is_none());
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let lain = bones(&stepper, walker_id()).expect("bones");

  stepper.step([]);
  assert!(Arc::ptr_eq(&lain, &bones(&stepper, walker_id()).expect("bones")));
}

#[test]
fn the_dead_fall_once_and_lie_as_they_fell_offline_and_back() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);

  stepper.step([]);
  stepper.edit(|state, _| {
    state
      .world
      .objects
      .set_creature(walker_id(), ObjectCreature { health: 0.0 });
  });
  stepper.step([]);
  assert!(down(&stepper, walker_id()).is_some_and(Knockdown::is_falling));
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let lain: Knockdown = down(&stepper, walker_id()).expect("it lies").clone();
  let bones: Vec<Mat4> = stepper
    .get_state()
    .find_fallen_bones(walker_id())
    .expect("bones")
    .to_vec();

  stepper.edit(|state, _| {
    state.world.objects.take_offline(walker_id());
  });
  stepper.step([]);
  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), None);

  stepper.edit(|state, tick| {
    state.world.objects.bring_online(walker_id(), tick);
  });

  stepper.run([], 200);

  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));
  assert_eq!(
    &*stepper.get_state().find_fallen_bones(walker_id()).expect("bones"),
    &bones[..]
  );
}

/// Creates a stepper whose dead walker lies online again after a time offline.
fn lying_dead_stepper() -> SyncTestStepper {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);

  stepper.step([]);
  stepper.step([run_action("set_health", Some(walker_id()), &[("health", "0")])]);
  stepper.step([]);
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));
  switch(&mut stepper, false);
  switch(&mut stepper, true);
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));

  stepper
}

/// Takes the walker offline or brings it online, and steps once.
fn switch(stepper: &mut SyncTestStepper, is_online: bool) {
  stepper.edit(|state, tick| {
    if is_online {
      state.world.objects.bring_online(walker_id(), tick);
    } else {
      state.world.objects.take_offline(walker_id());
    }
  });
  stepper.step([]);
}

#[test]
fn a_body_brought_back_to_life_gets_up_where_it_lay() {
  let mut stepper: SyncTestStepper = lying_dead_stepper();
  let lain: Vec3 = feet(stepper.get_state(), walker_id());

  stepper.step([run_action("resurrect", Some(walker_id()), &[])]);
  step_until(&mut stepper, |stepper| down(stepper, walker_id()).is_none());
  stepper.step([]);

  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));
  assert!(feet(stepper.get_state(), walker_id()).distance(lain) < 2.0);
}

#[test]
fn a_body_brought_back_to_life_that_goes_offline_before_it_is_up_stays_where_it_lay() {
  let mut stepper: SyncTestStepper = lying_dead_stepper();
  let lain: Vec3 = feet(stepper.get_state(), walker_id());

  stepper.step([run_action("resurrect", Some(walker_id()), &[])]);
  switch(&mut stepper, false);

  assert!(feet(stepper.get_state(), walker_id()).distance(lain) < 2.0);
}

#[test]
fn a_creature_brought_back_to_life_offline_is_up_when_it_comes_online() {
  let mut stepper: SyncTestStepper = lying_dead_stepper();

  switch(&mut stepper, false);
  stepper.step([run_action("resurrect", Some(walker_id()), &[])]);
  switch(&mut stepper, true);

  assert!(down(&stepper, walker_id()).is_none());
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));
}

#[test]
fn the_player_brought_back_to_life_gets_up_and_walks() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);

  stepper.step([]);
  stepper.step([run_action("set_health", Some(player_id()), &[("health", "0")])]);
  stepper.step([]);
  step_until(&mut stepper, |stepper| is_lying(stepper, player_id()));
  stepper.step([run_action("resurrect", Some(player_id()), &[])]);
  step_until(&mut stepper, |stepper| down(stepper, player_id()).is_none());

  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Walk));
}

#[test]
fn the_player_falls_with_its_eye_and_a_new_pose_or_flight_stands_it_at_once() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);
  let eye = |stepper: &SyncTestStepper| {
    stepper
      .get_state()
      .world
      .stores
      .character_bodies
      .get(player_id())
      .expect("a body")
      .get_camera()
      .position
  };

  stepper.step([]);
  stepper.step([knock_down(player_id())]);
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Down));
  step_until(&mut stepper, |stepper| is_lying(stepper, player_id()));
  assert!(eye(&stepper).y < 0.9, "{}", eye(&stepper));
  assert!(eye(&stepper).distance(PLAYER) < 6.0);

  stepper.step([world_command(GameWorldCommand::Noclip)]);
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Fly));
  assert!(down(&stepper, player_id()).is_none());
}

#[test]
fn a_player_lowers_its_sights_as_it_falls_and_gets_up_with_them_lowered() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| {
    let mut game: GameState = armed_walking_state();

    static_data_mut(&mut game).creature_shapes = creature_shapes();
    arm(&mut game, (player_id(), 30));

    game
  });
  let is_aiming = |stepper: &SyncTestStepper| {
    stepper
      .get_state()
      .get_hand_frame()
      .is_some_and(|hand| hand.hand.is_aiming)
  };

  stepper.run([], 60);
  stepper.step([player_control(GameControl::Weapon(WeaponCommand::Aim {
    is_down: true,
  }))]);
  assert!(is_aiming(&stepper));
  stepper.step([knock_down(player_id())]);
  stepper.step([]);
  assert!(down(&stepper, player_id()).is_some());
  assert!(!is_aiming(&stepper));
  step_until(&mut stepper, |stepper| down(stepper, player_id()).is_none());
  assert!(!is_aiming(&stepper));
}

#[test]
fn refuses_to_knock_down_or_stagger_what_nothing_moves() {
  let mut state: GameState = fall_state();

  let player: u64 = state.world.player.get_raw();
  let mut stagger = |object: u64| state.run_action(&GameActionCommand::new("stagger").with_object(object));

  assert_eq!(
    stagger(9_999),
    Err(GameActionError::Object(String::from("the game has no object 9999")))
  );
  assert_eq!(
    stagger(player),
    Err(GameActionError::Creature(CreatureError::NeverStaggers {
      object: player
    }))
  );
  assert!(state.world.stores.requests.is_empty());
}

#[test]
fn two_fall_together_and_both_get_up() {
  let mut stepper: SyncTestStepper = fallen_stepper();

  stepper.step([knock_down(player_id())]);
  assert!([walker_id(), player_id()].map(|id| down(&stepper, id).is_some()) == [true; 2]);
  step_until(&mut stepper, |stepper| {
    [walker_id(), player_id()].map(|id| down(stepper, id).is_none()) == [true; 2]
  });
}

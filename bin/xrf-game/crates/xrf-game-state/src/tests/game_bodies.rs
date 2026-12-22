//! Holds that bullets meet creatures where their records stand, whenever they came online, and that a creature without
//! a body says why.

use std::time::Duration;

use xrf_game_ballistics::{BodyRayHit, BulletTargets};
use xrf_game_body::CreatureBodies;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_loop::{LoopState, LoopTime};
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectVisual, TeleportCause,
};
use xrf_game_simulation::RingFormation;
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::body::creature_poser::CreaturePoser;
use crate::fixtures::fixture_states::{LEVEL, record, squad_id, squad_members, squad_state, state};
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_system::GameSystem;

/// Brings a new creature wearing `visual` online at `position` between ticks, as a console spawn or A-Life does in
/// play, returning its id.
fn spawn(objects: &mut ObjectRegistry, visual: &str, position: Vec3) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(
          String::from("spawned"),
          ClsId::AiStlS,
          position,
          ObjectRecord::NO_SPAWN_ID,
        )
      },
      Some(LEVEL),
    )
    .expect("expect a free id");

  objects.set_creature(id, ObjectCreature { health: 1.0 });
  objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));
  objects.bring_online(id, 0);

  id
}

/// Hands on what was done to objects and steps the bodies at `tick`, as the loop does after A-Life and animation.
fn step_bodies(state: &mut GameState, tick: u64) {
  let mut events: Vec<GameEvent> = Vec::new();

  state.apply_deferred();
  state
    .step_system(
      GameSystem::Simulate(SimulateSystem::Body),
      &LoopTime {
        tick,
        step: Duration::from_millis(10),
      },
      &mut events,
    )
    .expect("expect the bodies to step");
}

/// The creatures a ray from `start` along `+z` meets in `state` at tick `tick`.
fn cast(state: &GameState, start: Vec3, tick: u64) -> Vec<ObjectId> {
  let hits: Vec<BodyRayHit> = GameBulletTargets {
    poser: CreaturePoser {
      bodies: &state.world.stores.bodies,
      motions: &state.world.stores.animation.motions,
      time: LoopTime {
        tick,
        step: Duration::from_millis(10),
      },
    },
    body_models: state.caches.get_body_models(),
    knockdowns: &state.world.stores.knockdowns,
    fallen_poses: state.caches.get_fallen_poses(),
    objects: &state.world.objects,
  }
  .cast_ray(start, Vec3::new(0.0, 0.0, 20.0), None);

  hits.into_iter().map(|hit| hit.target.object).collect()
}

// A creature brought online after the game opened has a body from the next body step and is met where its record
// stands: the fixture's box rides a metre up and a metre forward of its place.
#[test]
fn meets_a_creature_spawned_in_play() {
  let mut state: GameState = state();

  step_bodies(&mut state, 0);

  let at: Vec3 = Vec3::new(500.0, 0.0, 500.0);
  let spawned: ObjectId = spawn(&mut state.world.objects, FixtureSkeletons::VISUAL, at);

  assert_eq!(cast(&state, at + Vec3::new(0.0, 1.0, -5.0), 1), Vec::<ObjectId>::new());

  step_bodies(&mut state, 1);

  assert_eq!(cast(&state, at + Vec3::new(0.0, 1.0, -5.0), 2), [spawned]);
  assert_eq!(cast(&state, at + Vec3::new(0.0, 3.0, -5.0), 2), Vec::<ObjectId>::new());
}

// A squad member stands, and is met, at its record's place: nothing sets it off by its place in its squad's ring.
#[test]
fn meets_a_squad_member_at_its_record_not_off_by_a_ring() {
  let mut state: GameState = squad_state();
  let member: ObjectId = squad_members()[1];
  let objects: &mut ObjectRegistry = &mut state.world.objects;

  objects.set_visual(
    member,
    ObjectVisual::of_name(FixtureSkeletons::VISUAL).expect("a visual"),
  );
  assert!(objects.get_group_members(squad_id()).contains(&member));

  let standing: ObjectPlace = objects.get_place(member).expect("the member");
  let place: Vec3 = standing.position;

  // Unturned, so the fixture's box stands a metre up and a metre forward along `+z`.
  objects.teleport_to(
    member,
    ObjectPlace {
      direction: Vec3::ZERO,
      ..standing
    },
    TeleportCause::Pose,
  );

  let ring: Vec3 = RingFormation {
    count: squad_members().len(),
  }
  .get_offset(1);

  step_bodies(&mut state, 0);

  assert!(cast(&state, place + Vec3::new(0.0, 1.0, -5.0), 1).contains(&member));
  assert!(!cast(&state, place + ring + Vec3::new(0.0, 1.0, -5.0), 1).contains(&member));
}

// A creature whose visual's skeleton does not read keeps why in the state.
#[test]
fn reports_a_creature_whose_skeleton_does_not_read() {
  let mut state: GameState = state();
  let broken: ObjectId = spawn(
    &mut state.world.objects,
    "monsters\\missing\\missing",
    Vec3::new(-300.0, 0.0, 0.0),
  );

  step_bodies(&mut state, 0);

  let bodies: &CreatureBodies = &state.world.stores.bodies;

  assert!(bodies.get(broken).is_none());
  assert!(
    bodies
      .get_missing()
      .get(broken)
      .is_some_and(|reason| reason.contains("monsters\\missing\\missing")),
    "{:?}",
    bodies.get_missing().get(broken)
  );
}

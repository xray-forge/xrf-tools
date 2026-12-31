//! Bullets meet creatures where their records stand, and a creature without a body reports why.

use std::time::Duration;

use xrf_game_ballistics::{BodyRayHit, BodySweepHit, BulletTargets};
use xrf_game_body::CreatureBodies;
use xrf_game_body::fixtures::fixture_skeletons::FixtureSkeletons;
use xrf_game_loop::{LoopState, LoopTime};
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectVisual, TeleportCause,
};
use xrf_game_simulation::RingFormation;
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::fixtures::fixture_states::{LEVEL, record, squad_id, squad_members, squad_state, state};
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_system::GameSystem;

fn spawn(objects: &mut ObjectRegistry, visual: &str, position: Vec3) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        direction: Vec3::ZERO,
        ..record(String::from("spawned"), "stalker", position)
      },
      Some(*LEVEL),
    )
    .expect("expect a free id");

  objects.set_creature(id, ObjectCreature { health: 1.0 });
  objects.set_visual(id, ObjectVisual::of_name(visual).expect("a visual"));
  objects.bring_online(id, 0);

  id
}

/// In the loop's order, after A-Life and animation.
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

fn targets(state: &GameState, tick: u64) -> GameBulletTargets<'_> {
  GameBulletTargets {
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
}

fn cast(state: &GameState, start: Vec3, tick: u64) -> Vec<ObjectId> {
  let hits: Vec<BodyRayHit> = targets(state, tick).cast_ray(start, Vec3::new(0.0, 0.0, 20.0), None);

  hits.into_iter().map(|hit| hit.target.object).collect()
}

// The fixture's box is a metre up and a metre forward of the record.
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

#[test]
fn a_ball_touches_a_creature_its_radius_before_a_ray_does_and_skips_the_one_named() {
  let mut state: GameState = state();
  let at: Vec3 = Vec3::new(500.0, 0.0, 500.0);
  let spawned: ObjectId = spawn(&mut state.world.objects, FixtureSkeletons::VISUAL, at);

  step_bodies(&mut state, 1);

  let bodies: GameBulletTargets<'_> = targets(&state, 2);
  let (start, way): (Vec3, Vec3) = (at + Vec3::new(0.0, 1.0, -5.0), Vec3::Z * 20.0);
  let met: BodySweepHit = bodies.sweep_sphere(start, 0.05, way, None).expect("the creature");

  assert!((bodies.cast_ray(start, way, None)[0].distance - met.distance - 0.05).abs() < 1e-3);
  assert!(met.normal.abs_diff_eq(Vec3::NEG_Z, 1e-3), "{met:?}");
  assert_eq!(bodies.sweep_sphere(start, 0.05, way, Some(spawned)), None);
}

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

  // Unturned, so the box is a metre up and a metre forward along `+z`.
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

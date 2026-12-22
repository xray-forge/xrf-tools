//! Throws bodies by the hits they take: the actor by X-Ray's rules, other creatures by how hard they are struck.

use std::time::Duration;

use xrf_game_contract::{Hit, HitKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::character_body::CharacterBody;
use crate::knockback::knockback::Knockback;
use crate::knockback::knockback_context::KnockbackContext;
use crate::mode::movement_mode::MovementMode;
use crate::mover::Mover;
use crate::tests::fixtures::{objects, player_id};

/// Kilograms of every body here.
const MASS: f32 = 80.0;

/// The velocity every body goes at before it is struck.
const GOING: Vec3 = Vec3::new(1.0, 0.0, 2.0);

/// Creates a hit of `kind` along `+x` with `impulse`.
fn hit(kind: HitKind, impulse: f32) -> Hit {
  Hit {
    target: player_id(),
    owner: player_id(),
    weapon: None,
    bone: None,
    kind,
    power: 0.1,
    armor_piercing: 0.0,
    direction: Vec3::X,
    impulse,
  }
}

/// The actor's launch by a hit giving it `speed` along `+x`: up for 0.3 s in the air besides.
fn thrown(speed: f32) -> Vec3 {
  Vec3::new(speed, -PhysicsWorld::GRAVITY.y * 0.15, 0.0)
}

/// Returns the mover of a creature of `health`, moved in `mode`, after `hits`; one walking by keys has a body, off the
/// ground for `air_time`.
fn strike(mode: MovementMode, health: f32, air_time: f32, hits: &[Hit]) -> Mover {
  let id: ObjectId = player_id();
  let mut objects: ObjectRegistry = objects();
  let mut movers: Store<Mover, Online> = Store::default();
  let mut bodies: Store<CharacterBody, Online> = Store::default();

  objects.set_creature(id, ObjectCreature { health });
  movers.insert(
    id,
    Mover {
      velocity: GOING,
      ..Mover::new(mode)
    },
    0,
  );

  if mode != MovementMode::NavWalk {
    let mut body: CharacterBody = CharacterBody::default();

    body.walk.air_time = air_time;
    bodies.insert(id, body, 0);
  }

  Knockback::step(
    &LoopTime {
      tick: 1,
      step: Duration::from_millis(10),
    },
    KnockbackContext {
      hits,
      movers: &mut movers,
      bodies: &bodies,
      objects: &objects,
      mass: &|_| MASS,
    },
  );

  movers.get(id).expect("the mover").clone()
}

#[test]
fn stops_the_actor_on_the_ground_and_throws_it_by_wounds_and_explosions_alone() {
  for (kind, air_time, velocity, launch) in [
    (HitKind::Wound, 0.0, Vec3::ZERO, Some(thrown(2.0))),
    // An explosion adds to how it goes.
    (HitKind::Explosion, 0.0, GOING, Some(thrown(2.0))),
    (HitKind::Strike, 0.0, Vec3::ZERO, None),
    (HitKind::Burn, 0.0, Vec3::ZERO, None),
    (HitKind::FireWound, 0.0, GOING, None),
    (HitKind::Radiation, 0.0, GOING, None),
    // In the air nothing stops it, and a wound lifts it no more.
    (HitKind::Wound, 0.5, GOING, Some(Vec3::X * 2.0)),
    (HitKind::Strike, 0.5, GOING, None),
  ] {
    let mover: Mover = strike(MovementMode::Walk, 1.0, air_time, &[hit(kind, 160.0)]);

    assert_eq!((mover.velocity, mover.launch), (velocity, launch), "{kind:?}");
  }
}

#[test]
fn only_stops_the_actor_by_a_wound_that_hardly_pushes_or_pushes_nowhere() {
  let still: Hit = Hit {
    direction: Vec3::ZERO,
    ..hit(HitKind::Wound, 800.0)
  };

  for hit in [hit(HitKind::Wound, 20.0), still] {
    let mover: Mover = strike(MovementMode::Walk, 1.0, 0.0, &[hit]);

    assert_eq!((mover.velocity, mover.launch), (Vec3::ZERO, None));
  }
}

#[test]
fn throws_a_creature_by_a_blast_or_a_hard_hit_and_up_off_the_ground() {
  let throw = |kind: HitKind, speed: f32| strike(MovementMode::NavWalk, 1.0, 0.0, &[hit(kind, speed * MASS)]).launch;

  assert_eq!(throw(HitKind::FireWound, 2.0), None, "a bullet throws no man");
  assert_eq!(throw(HitKind::Wound, 2.9), None);
  assert_eq!(throw(HitKind::Explosion, 0.4), None);

  for (kind, speed) in [(HitKind::Wound, 5.0), (HitKind::Explosion, 1.0)] {
    let launch: Vec3 = throw(kind, speed).expect("it is thrown");

    assert!((launch.length() - speed).abs() < 1e-4 && launch.x > 0.0, "{launch}");
    assert!(launch.y > 0.25 * speed, "{launch} leaves the ground");
  }
}

#[test]
fn throws_by_the_hardest_hit_of_a_tick_no_faster_than_its_limit() {
  let mover: Mover = strike(
    MovementMode::Walk,
    1.0,
    0.0,
    &[
      hit(HitKind::Wound, 80.0),
      hit(HitKind::Wound, 240.0),
      hit(HitKind::Wound, 160.0),
    ],
  );

  assert_eq!(mover.launch, Some(thrown(3.0)));

  let mover: Mover = strike(MovementMode::Walk, 1.0, 0.0, &[hit(HitKind::Wound, 1800.0)]);

  assert_eq!(mover.launch, Some(thrown(Knockback::MOST_SPEED)));
}

#[test]
fn leaves_the_dead_and_the_flying_as_they_go() {
  for (mode, health) in [
    (MovementMode::NavWalk, 0.0),
    (MovementMode::Walk, 0.0),
    (MovementMode::Fly, 1.0),
  ] {
    let mover: Mover = strike(mode, health, 0.0, &[hit(HitKind::Explosion, 800.0)]);

    assert_eq!((mover.velocity, mover.launch), (GOING, None), "{mode:?}");
  }
}

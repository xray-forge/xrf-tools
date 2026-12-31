//! A loose object rests once it and all that touch it are still.

use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstaclePart, ObstacleShape};

use crate::rigid::rigid_bodies::RigidBodies;
use crate::rigid::rigid_body::RigidBody;
use crate::rigid::rigid_body_motion::RigidBodyMotion;

const MOVING: RigidBody = RigidBody {
  rotation: Quat::IDENTITY,
  velocity: Vec3::ZERO,
  spin: Vec3::ZERO,
  origin: Vec3::ZERO,
  anchor: Vec3::ZERO,
  anchor_rotation: Quat::IDENTITY,
  calm: 0.0,
  grounded: 1.0,
};

const CALM: RigidBody = RigidBody { calm: 1.0, ..MOVING };

const WORN_OUT: RigidBody = RigidBody {
  grounded: 6.0,
  ..MOVING
};

/// Returns which of `bodies` rest, each a metre across and standing at its `x`.
fn find_resting(bodies: &[(f32, RigidBody)]) -> Vec<bool> {
  let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    half_extents: Vec3::splat(0.5),
  }])
  .expect("a box");
  let motions: Vec<RigidBodyMotion> = bodies
    .iter()
    .map(|(x, body)| {
      let position: Vec3 = Vec3::X * *x;

      RigidBodyMotion {
        id: ObjectId::of_index(0),
        shape: shape.clone(),
        mass: 1.0,
        place: ObjectPlace {
          position,
          direction: Vec3::ZERO,
          level: None,
          game_vertex: None,
        },
        before: *body,
        state: body.to_state(position),
      }
    })
    .collect();
  let after: Vec<RigidBody> = bodies.iter().map(|(_, body)| *body).collect();

  RigidBodies::find_resting(&motions, &after)
}

#[test]
fn a_body_rests_when_calm_or_worn_out_alone_or_among_such() {
  assert_eq!(find_resting(&[(0.0, CALM)]), [true]);
  assert_eq!(find_resting(&[(0.0, MOVING)]), [false]);
  assert_eq!(find_resting(&[(0.0, CALM), (1.0, WORN_OUT), (2.0, CALM)]), [true; 3]);
}

#[test]
fn no_body_rests_on_one_that_moves_however_long_it_has_been_down() {
  assert_eq!(
    find_resting(&[(0.0, WORN_OUT), (1.0, CALM), (2.0, MOVING), (4.0, CALM)]),
    [false, false, false, true]
  );
}

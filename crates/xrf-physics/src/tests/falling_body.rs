//! Loose bodies: they fall, tip over, come to rest on the level and on what lies there, and push each other apart.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use xrf_math::glam::{Quat, Vec3};

use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::rigid::falling_body::FallingBody;
use crate::rigid::rigid_body_state::RigidBodyState;
use crate::rigid::still_body::StillBody;
use crate::tests::fixtures::STEP;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

/// Half the size of a long thin body, like a rifle's: 0.8 m long, 0.2 m tall and 0.06 m wide.
const RIFLE: Vec3 = Vec3::new(0.03, 0.1, 0.4);

fn create_shape(half_extents: Vec3) -> ObstacleShape {
  ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    half_extents,
  }])
  .expect("a box")
}

fn place(position: Vec3) -> RigidBodyState {
  RigidBodyState {
    position,
    rotation: Quat::IDENTITY,
    linear_velocity: Vec3::ZERO,
    angular_velocity: Vec3::ZERO,
  }
}

fn step(world: &PhysicsWorld, shape: &ObstacleShape, states: &mut [RigidBodyState], still: &[StillBody<'_>]) {
  let mut bodies: Vec<FallingBody<'_>> = states
    .iter_mut()
    .map(|state| FallingBody {
      shape,
      mass: 3.0,
      state,
    })
    .collect();

  world.step_bodies(STEP, &mut bodies, still).expect("stepped");
}

#[test]
fn a_thin_body_falls_and_lies_on_its_side() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: ObstacleShape = create_shape(RIFLE);
  let mut states: [RigidBodyState; 1] = [RigidBodyState {
    angular_velocity: Vec3::Z * 2.0,
    ..place(Vec3::Y * 1.2)
  }];

  for _ in 0..300 {
    step(&world, &shape, &mut states, &[]);
  }

  let [state] = states;

  assert!(
    (state.position.y - RIFLE.x).abs() < 0.03,
    "it lies at {}",
    state.position
  );
  assert!(
    (state.rotation * Vec3::Y).y.abs() < 0.1,
    "its tall side lies along the ground"
  );
  assert!(state.linear_velocity.length() < 0.05 && state.angular_velocity.length() < 0.1);
}

#[test]
fn a_body_comes_to_rest_on_one_that_lies_still() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: ObstacleShape = create_shape(Vec3::splat(0.2));
  let below: StillBody<'_> = StillBody {
    shape: &shape,
    place: place(Vec3::Y * 0.2).get_place(),
  };
  let mut states: [RigidBodyState; 1] = [place(Vec3::Y)];

  for _ in 0..200 {
    step(&world, &shape, &mut states, &[below]);
  }

  assert!(
    (states[0].position.y - 0.6).abs() < 0.03,
    "it lies at {}",
    states[0].position
  );
}

#[test]
fn a_thin_body_across_another_hardly_sinks_into_it() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let flat: Vec3 = Vec3::new(0.4, 0.018, 0.05);
  let shape: ObstacleShape = create_shape(flat);
  let mut states: [RigidBodyState; 2] = [
    place(Vec3::Y * 0.1),
    RigidBodyState {
      rotation: Quat::from_rotation_y(FRAC_PI_2),
      ..place(Vec3::Y * 0.6)
    },
  ];

  for _ in 0..300 {
    step(&world, &shape, &mut states, &[]);
  }

  let apart: f32 = states[1].position.y - states[0].position.y;

  assert!((apart - 2.0 * flat.y).abs() < 0.008, "they are {apart} apart");
}

#[test]
fn a_box_is_in_the_bodies_it_touches() {
  let shape: ObstacleShape = create_shape(Vec3::splat(0.5));
  let turned: StillBody<'_> = StillBody {
    shape: &shape,
    place: RigidBodyState {
      rotation: Quat::from_rotation_y(FRAC_PI_4),
      ..place(Vec3::ZERO)
    }
    .get_place(),
  };
  let is_in = |x: f32, z: f32| {
    PhysicsWorld::is_box_in_bodies(Vec3::new(x, 0.0, z), Quat::IDENTITY, Vec3::splat(0.1), &[turned]).expect("answered")
  };

  assert!(is_in(0.0, 0.0), "within it");
  assert!(is_in(0.7, 0.0), "at its corner");
  assert!(!is_in(0.6, 0.6), "beside a face, yet within the box around it");
  assert!(!PhysicsWorld::is_box_in_bodies(Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.1), &[]).expect("answered"));
}

#[test]
fn bodies_started_inside_each_other_part() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: ObstacleShape = create_shape(Vec3::splat(0.1));
  let mut states: [RigidBodyState; 2] = [place(Vec3::Y * 0.5), place(Vec3::new(0.03, 0.5, 0.0))];

  for _ in 0..300 {
    step(&world, &shape, &mut states, &[]);
  }

  let apart: Vec3 = (states[0].position - states[1].position).abs();

  assert!(apart.max_element() > 0.17, "they are {apart} apart");
}

#[test]
fn a_fall_goes_on_from_a_copy_of_its_state_bit_for_bit() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: ObstacleShape = create_shape(RIFLE);
  let mut states: [RigidBodyState; 2] = [place(Vec3::Y * 0.6), place(Vec3::new(0.05, 0.9, 0.1))];

  for _ in 0..40 {
    step(&world, &shape, &mut states, &[]);
  }

  let mut copied: [RigidBodyState; 2] = states;

  for _ in 0..40 {
    step(&world, &shape, &mut states, &[]);
  }

  for _ in 0..40 {
    step(&world, &shape, &mut copied, &[]);
  }

  assert_eq!(states, copied);
}

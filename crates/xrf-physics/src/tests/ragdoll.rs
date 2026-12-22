use xrf_job::testing::create_test_pool;
use xrf_math::glam::{Quat, Vec3};

use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::ragdoll::falling_ragdoll::FallingRagdoll;
use crate::ragdoll::joint_range::JointRange;
use crate::ragdoll::ragdoll_part::RagdollPart;
use crate::ragdoll::ragdoll_shape::RagdollShape;
use crate::ragdoll::rigid_body_state::RigidBodyState;
use crate::ragdoll::still_body::StillBody;
use crate::tests::fixtures::STEP;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

/// Half the height of the fixture's body, in metres.
const HALF: f32 = 0.8;

/// Three rods 0.5 m long one over another, a knee and a neck: the middle one is the root.
fn create_parts() -> Vec<RagdollPart> {
  let rod = |parent: Option<usize>, height: f32, ranges: [JointRange; 3]| RagdollPart {
    parent,
    pieces: vec![ObstaclePart::Capsule {
      center: Vec3::Y * 0.25,
      rotation: Quat::IDENTITY,
      half_height: 0.15,
      radius: 0.1,
    }],
    place: ObstaclePlace {
      position: Vec3::Y * height,
      rotation: Quat::IDENTITY,
    },
    mass: 20.0,
    ranges,
    twist: 1,
  };
  let bend = JointRange { min: -1.0, max: 1.0 };

  vec![
    rod(None, 0.5, [JointRange::default(); 3]),
    rod(Some(0), 1.0, [bend; 3]),
    rod(Some(0), 0.0, [bend, JointRange::default(), JointRange::default()]),
  ]
}

fn create_shape() -> RagdollShape {
  RagdollShape::new(&create_parts()).expect("a ragdoll")
}

/// The fixture's body standing at `position`, going at `velocity`.
fn stand(position: Vec3, velocity: Vec3) -> Vec<RigidBodyState> {
  create_parts()
    .iter()
    .map(|part| RigidBodyState {
      position: position + part.place.position,
      rotation: part.place.rotation,
      linear_velocity: velocity,
      angular_velocity: Vec3::ZERO,
    })
    .collect()
}

fn find_center(shape: &RagdollShape, parts: &[RigidBodyState]) -> Vec3 {
  shape.find_center(parts.iter().map(RigidBodyState::get_place))
}

fn step(world: &PhysicsWorld, shape: &RagdollShape, bodies: &mut [Vec<RigidBodyState>], still: &[StillBody<'_>]) {
  let mut ragdolls: Vec<FallingRagdoll<'_>> = bodies.iter_mut().map(|parts| FallingRagdoll { shape, parts }).collect();

  world.step_ragdolls(STEP, &mut ragdolls, still).expect("stepped");
}

#[test]
fn falls_and_comes_to_rest_on_the_level() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let mut bodies: [Vec<RigidBodyState>; 1] = [stand(Vec3::Y * 0.05, Vec3::X * 2.0)];

  assert!(find_center(&shape, &bodies[0]).y > 0.7);

  for _ in 0..400 {
    step(&world, &shape, &mut bodies, &[]);
  }

  let center: Vec3 = find_center(&shape, &bodies[0]);

  assert!((0.05..0.3).contains(&center.y), "lies on the floor: {center}");
  assert!(center.x > 0.2, "went as it was thrown: {center}");
  assert!(
    bodies[0].iter().all(|part| part.linear_velocity.length() < 0.2),
    "{:?}",
    bodies[0]
  );
}

#[test]
fn keeps_its_parts_joined() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let mut bodies: [Vec<RigidBodyState>; 1] = [stand(Vec3::Y, Vec3::new(6.0, 3.0, 0.0))];

  for _ in 0..200 {
    step(&world, &shape, &mut bodies, &[]);

    let [root, upper, lower]: &[RigidBodyState; 3] = bodies[0].as_slice().try_into().expect("three parts");

    assert!((root.position + root.rotation * (Vec3::Y * 0.5)).distance(upper.position) < 0.05);
    assert!((lower.position + lower.rotation * (Vec3::Y * 0.5)).distance(root.position) < 0.05);
  }
}

#[test]
fn falls_the_same_from_the_same_parts_whatever_fell_before() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let other: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let mut bodies: [Vec<RigidBodyState>; 2] = [
    stand(Vec3::ZERO, Vec3::X * 3.0),
    stand(Vec3::X * 0.5, Vec3::NEG_X * 3.0),
  ];

  for _ in 0..60 {
    step(&world, &shape, &mut bodies, &[]);
  }

  let mut loaded: [Vec<RigidBodyState>; 2] = bodies.clone();
  let loaded_shape: RagdollShape = create_shape();

  for _ in 0..60 {
    step(&world, &shape, &mut bodies, &[]);
    step(&other, &loaded_shape, &mut loaded, &[]);

    assert_eq!(bodies, loaded);
  }
}

#[test]
fn falls_the_same_whatever_falls_out_of_reach_and_whatever_the_pool() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let near: [Vec<RigidBodyState>; 2] = [
    stand(Vec3::ZERO, Vec3::X * 3.0),
    stand(Vec3::X * 0.5, Vec3::NEG_X * 3.0),
  ];
  let far: Vec<RigidBodyState> = stand(Vec3::Z * 15.0, Vec3::X);
  let fall = |workers: usize, mut bodies: Vec<Vec<RigidBodyState>>| -> Vec<Vec<RigidBodyState>> {
    create_test_pool(workers).install(|| {
      for _ in 0..60 {
        step(&world, &shape, &mut bodies, &[]);
      }
    });

    bodies
  };
  let alone: Vec<Vec<RigidBodyState>> = fall(1, near.to_vec());
  let shared: Vec<Vec<RigidBodyState>> = fall(4, vec![far, near[0].clone(), near[1].clone()]);

  assert_eq!(alone, shared[1..]);
}

#[test]
fn falls_on_still_bodies_and_leaves_them() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let lying: Vec<RigidBodyState> = vec![
    RigidBodyState {
      position: Vec3::new(-0.25, 0.1, 0.0),
      rotation: Quat::from_rotation_z(-core::f32::consts::FRAC_PI_2),
      ..RigidBodyState::default()
    };
    3
  ];
  let still: Vec<StillBody<'_>> = shape.iter_still(&lying).collect();
  let mut bodies: [Vec<RigidBodyState>; 1] = [stand(Vec3::Y * 0.3, Vec3::ZERO)];
  let mut lowest: f32 = f32::MAX;

  for _ in 0..30 {
    step(&world, &shape, &mut bodies, &still);
    lowest = lowest.min(bodies[0][2].position.y);
  }

  assert!(lowest > 0.15, "the feet stay on the body lying under them: {lowest}");
}

#[test]
fn goes_on_as_its_poses_went() {
  let shape: RagdollShape = create_shape();
  let places = |turn: f32| -> Vec<ObstaclePlace> {
    let turn: Quat = Quat::from_rotation_y(turn);

    create_parts()
      .iter()
      .map(|part| ObstaclePlace {
        position: turn * (part.place.position + Vec3::X * 2.0),
        rotation: turn,
      })
      .collect()
  };

  for part in shape.find_motion(&places(0.0), &places(0.01), 0.01) {
    assert!(part.angular_velocity.abs_diff_eq(Vec3::Y, 1e-2), "{part:?}");
    assert!(part.linear_velocity.abs_diff_eq(Vec3::NEG_Z * 2.0, 2e-2), "{part:?}");
  }
}

#[test]
fn refuses_parts_out_of_order_and_states_of_another_form() {
  let mut parts: Vec<RagdollPart> = create_parts();

  parts[1].parent = Some(2);
  assert!(RagdollShape::new(&parts).is_err());
  parts[1].parent = None;
  assert!(RagdollShape::new(&parts).is_err());
  assert!(RagdollShape::new(&[]).is_err());

  let world: PhysicsWorld = Form::default().add_floor().build();
  let shape: RagdollShape = create_shape();
  let mut short: Vec<RigidBodyState> = stand(Vec3::Y * HALF, Vec3::ZERO);

  short.pop();
  assert!(
    world
      .step_ragdolls(
        STEP,
        &mut [FallingRagdoll {
          shape: &shape,
          parts: &mut short
        }],
        &[]
      )
      .is_err()
  );
}

#[test]
fn throws_the_whole_by_the_blow_and_turns_it_about_the_part_struck() {
  let shape: RagdollShape = create_shape();
  let mut whole: Vec<RigidBodyState> = stand(Vec3::ZERO, Vec3::X);
  let mut struck: Vec<RigidBodyState> = whole.clone();

  shape.throw(&mut whole, Vec3::Z * 2.0, None);
  shape.throw(&mut struck, Vec3::Z * 2.0, Some(1));

  assert!(
    whole
      .iter()
      .all(|part| part.linear_velocity == Vec3::new(1.0, 0.0, 2.0))
  );
  assert!(whole.iter().all(|part| part.angular_velocity == Vec3::ZERO));

  // The head goes ahead and the feet behind, and the whole as fast as unspun.
  let velocity: Vec3 = shape.find_velocity(&struck);

  assert!(velocity.abs_diff_eq(Vec3::new(1.0, 0.0, 2.0), 1e-4), "{velocity}");
  assert!(struck[1].linear_velocity.z > 2.5);
  assert!(struck[2].linear_velocity.z < 1.5);
  assert!(struck[0].angular_velocity.x > 0.5);
}

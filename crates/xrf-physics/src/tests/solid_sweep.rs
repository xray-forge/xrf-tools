use xrf_math::glam::{Quat, Vec3};

use crate::level::solid_sweep_hit::SolidSweepHit;
use crate::obstacle::obstacle_motion::ObstacleMotion;
use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

const RADIUS: f32 = 0.5;

fn sweep(world: &PhysicsWorld, center: Vec3, motion: Vec3) -> Option<SolidSweepHit> {
  world.sweep_solid_sphere(center, RADIUS, motion).expect("a sweep")
}

fn add_crate(world: &mut PhysicsWorld, motion: ObstacleMotion) {
  let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Box {
    center: Vec3::ZERO,
    rotation: Quat::IDENTITY,
    half_extents: Vec3::splat(0.5),
  }])
  .expect("a crate");
  let place: ObstaclePlace = ObstaclePlace {
    position: Vec3::new(3.0, 1.0, 0.0),
    rotation: Quat::IDENTITY,
  };

  world.create_obstacle(&shape, motion, place).expect("an obstacle");
}

#[test]
fn a_sphere_stops_its_radius_short_of_a_solid_wall_and_passes_a_bush() {
  let world: PhysicsWorld = Form::default()
    .made_of(Form::BUSH)
    .add_wall(2.0)
    .made_of(Form::SOLID)
    .add_wall(8.0)
    .build();
  let hit: SolidSweepHit = sweep(&world, Vec3::new(0.0, 1.0, 0.5), Vec3::X * 10.0).expect("the wall");

  assert!((hit.fraction - 0.75).abs() < 1e-3, "{hit:?}");
  assert!(hit.normal.abs_diff_eq(Vec3::NEG_X, 1e-3), "{hit:?}");
  assert_eq!(sweep(&world, Vec3::new(0.0, 1.0, 0.5), Vec3::X * 7.0), None);
}

#[test]
fn a_sphere_on_the_floor_is_stopped_only_when_it_moves_into_it() {
  let world: PhysicsWorld = Form::default().add_floor().build();
  let overlapping: Vec3 = Vec3::new(1.0, RADIUS - 0.01, 0.5);
  let hit: SolidSweepHit = sweep(&world, overlapping, Vec3::new(1.0, -0.1, 0.0)).expect("the floor");

  assert_eq!(hit.fraction, 0.0);
  assert!(hit.normal.abs_diff_eq(Vec3::Y, 1e-3), "{hit:?}");
  assert_eq!(sweep(&world, overlapping, Vec3::new(1.0, 0.1, 0.0)), None);
}

#[test]
fn a_static_obstacle_stops_a_sphere_and_a_kinematic_one_does_not() {
  let mut standing: PhysicsWorld = Form::default().add_floor().build();
  let mut moving: PhysicsWorld = Form::default().add_floor().build();

  add_crate(&mut standing, ObstacleMotion::Static);
  add_crate(&mut moving, ObstacleMotion::Kinematic);

  let from: Vec3 = Vec3::new(0.0, 1.0, 0.0);
  let hit: SolidSweepHit = sweep(&standing, from, Vec3::X * 4.0).expect("the crate");

  assert!((hit.fraction - 0.5).abs() < 1e-3, "{hit:?}");
  assert_eq!(sweep(&moving, from, Vec3::X * 4.0), None);
}

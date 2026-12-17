use std::f32::consts::FRAC_PI_4;

use xrf_math::glam::{Quat, Vec3};

use crate::character::character_controller_settings::CharacterControllerSettings;
use crate::obstacle::obstacle_motion::ObstacleMotion;
use crate::obstacle::obstacle_part::ObstaclePart;
use crate::obstacle::obstacle_place::ObstaclePlace;
use crate::obstacle::obstacle_shape::ObstacleShape;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

/// Half a box a metre wide, so a wall is met half a metre off, and 0.7 m off turned to an edge.
const HALF: Vec3 = Vec3::splat(0.5);

/// A floor with a wall of `material` at `x = 2`, facing the origin.
fn build_wall(material: u16) -> PhysicsWorld {
  Form::default()
    .made_of(Form::SOLID)
    .add_floor()
    .made_of(material)
    .add_wall(2.0)
    .build()
}

fn is_met(world: &PhysicsWorld, x: f32, rotation: Quat) -> bool {
  world
    .is_box_in_solid(Vec3::new(x, 1.5, 0.0), rotation, HALF)
    .expect("a box in range")
}

#[test]
fn meets_a_solid_face_from_either_side_to_its_edges() {
  let world: PhysicsWorld = build_wall(Form::SOLID);

  assert!(!is_met(&world, 1.49, Quat::IDENTITY));
  assert!(is_met(&world, 1.51, Quat::IDENTITY));
  assert!(
    is_met(&world, 2.2, Quat::IDENTITY),
    "its centre past the face, which looks away"
  );
  assert!(!is_met(&world, 2.51, Quat::IDENTITY));

  let turned: Quat = Quat::from_rotation_y(FRAC_PI_4);

  assert!(!is_met(&world, 1.28, turned));
  assert!(is_met(&world, 1.31, turned), "its edge, sharp, reaches 0.707 m");
}

#[test]
fn passes_passable_and_injurious_faces_characters_and_obstacles() {
  for material in [Form::BUSH, Form::WATER, Form::ACID] {
    assert!(
      !is_met(&build_wall(material), 2.0, Quat::IDENTITY),
      "material {material}"
    );
  }

  let mut world: PhysicsWorld = build_wall(Form::SOLID);
  let shape: ObstacleShape = ObstacleShape::new(&[ObstaclePart::Sphere {
    center: Vec3::ZERO,
    radius: 0.5,
  }])
  .expect("a form");

  world
    .create_character(&CharacterControllerSettings::default(), Vec3::new(-2.0, 0.0, 0.0))
    .expect("the character");
  world
    .create_obstacle(
      &shape,
      ObstacleMotion::Static,
      ObstaclePlace {
        position: Vec3::new(-4.0, 1.5, 0.0),
        rotation: Quat::IDENTITY,
      },
    )
    .expect("the obstacle");

  assert!(!is_met(&world, -2.0, Quat::IDENTITY));
  assert!(!is_met(&world, -4.0, Quat::IDENTITY));
}

#[test]
fn meets_nothing_without_a_level_and_refuses_an_empty_box() {
  let world: PhysicsWorld = PhysicsWorld::new().expect("a world");

  assert!(!is_met(&world, 0.0, Quat::IDENTITY));
  assert!(
    build_wall(Form::SOLID)
      .is_box_in_solid(Vec3::ONE, Quat::IDENTITY, Vec3::ZERO)
      .is_err()
  );
}

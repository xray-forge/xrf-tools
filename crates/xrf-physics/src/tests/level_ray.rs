use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};

use crate::character::character_controller_settings::CharacterControllerSettings;
use crate::level::level_ray_hit::LevelRayHit;
use crate::tests::form::Form;
use crate::world::physics_world::PhysicsWorld;

/// A floor with a wall of each kind across the way: a bush at 2 m, an injurious field at 4 m, water at 6 m and a solid
/// wall at 8 m.
fn build_walls() -> PhysicsWorld {
  Form::default()
    .made_of(Form::SOLID)
    .add_floor()
    .made_of(Form::BUSH)
    .add_wall(2.0)
    .made_of(Form::ACID)
    .add_wall(4.0)
    .made_of(Form::WATER)
    .add_wall(6.0)
    .made_of(Form::SOLID)
    .add_wall(8.0)
    .build()
}

/// The materials of `hits` with their distances rounded to the millimetre.
fn read_materials(hits: &[LevelRayHit]) -> Vec<(u16, f32)> {
  hits
    .iter()
    .map(|hit| (hit.material, (hit.distance * 1000.0).round() / 1000.0))
    .collect()
}

#[test]
fn crosses_every_face_nearest_first_with_its_material() {
  let world: PhysicsWorld = build_walls();
  let hits: Vec<LevelRayHit> = world
    .cast_level_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(10.0, 0.0, 0.0))
    .expect("a ray");

  assert_eq!(
    read_materials(&hits),
    vec![
      (Form::BUSH, 2.0),
      (Form::ACID, 4.0),
      (Form::WATER, 6.0),
      (Form::SOLID, 8.0)
    ]
  );
}

#[test]
fn reports_where_it_crossed_and_the_face_normal() {
  let world: PhysicsWorld = build_walls();
  let ahead: Vec<LevelRayHit> = world
    .cast_level_ray(Vec3::new(7.0, 1.0, 0.5), Vec3::new(2.0, 0.0, 0.0))
    .expect("a ray");
  let behind: Vec<LevelRayHit> = world
    .cast_level_ray(Vec3::new(9.0, 1.0, 0.5), Vec3::new(-2.0, 0.0, 0.0))
    .expect("a ray");

  assert_eq!(ahead.len(), 1);
  assert!(
    ahead[0].point.abs_diff_eq(Vec3::new(8.0, 1.0, 0.5), 1e-4),
    "{:?}",
    ahead[0]
  );
  assert!(ahead[0].normal.abs_diff_eq(Vec3::NEG_X, 1e-4), "{:?}", ahead[0]);
  // From behind the normal is still the face's, along the ray.
  assert_eq!(behind.len(), 1);
  assert!(behind[0].normal.abs_diff_eq(Vec3::NEG_X, 1e-4), "{:?}", behind[0]);
}

#[test]
fn ends_at_its_length() {
  let world: PhysicsWorld = build_walls();
  let hits: Vec<LevelRayHit> = world
    .cast_level_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(5.0, 0.0, 0.0))
    .expect("a ray");

  assert_eq!(read_materials(&hits), vec![(Form::BUSH, 2.0), (Form::ACID, 4.0)]);
  assert!(
    world
      .cast_level_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0))
      .expect("a ray")
      .is_empty()
  );
}

#[test]
fn never_hits_a_character() {
  let mut world: PhysicsWorld = build_walls();

  world
    .create_character(&CharacterControllerSettings::default(), Vec3::new(1.0, 0.0, 0.0))
    .expect("the character");

  let hits: Vec<LevelRayHit> = world
    .cast_level_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(3.0, 0.0, 0.0))
    .expect("a ray");

  assert_eq!(read_materials(&hits), vec![(Form::BUSH, 2.0)]);
}

// The floor spans 40 m square at the ground and the walls rise 3 m; a world without a level has no box.
#[test]
fn keeps_the_box_around_the_level() {
  assert_eq!(
    build_walls().get_level_bounds(),
    Some(Aabb {
      min: Vector3d::new(-20.0, 0.0, -20.0),
      max: Vector3d::new(20.0, 3.0, 20.0),
    })
  );
  assert_eq!(PhysicsWorld::new().expect("a world").get_level_bounds(), None);
}

#[test]
fn refuses_a_zero_direction() {
  assert!(build_walls().cast_level_ray(Vec3::ONE, Vec3::ZERO).is_err());
  assert!(build_walls().cast_solid_ray(Vec3::ONE, Vec3::ZERO).is_err());
}

// The bush, the field and the water are seen through, and a character in the way too.
#[test]
fn sees_through_all_but_the_first_solid_face() {
  let mut world: PhysicsWorld = build_walls();

  world
    .create_character(&CharacterControllerSettings::default(), Vec3::new(1.0, 0.0, 0.0))
    .expect("the character");

  let met: Option<f32> = world
    .cast_solid_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(10.0, 0.0, 0.0))
    .expect("a ray");

  assert!(met.is_some_and(|distance| (distance - 8.0).abs() < 1e-3), "{met:?}");
  assert_eq!(
    world
      .cast_solid_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(7.0, 0.0, 0.0))
      .expect("a ray"),
    None,
    "ends at its length"
  );
}

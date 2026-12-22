use xrf_job::testing::create_test_pool;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;

use crate::level::physics_level::PhysicsLevel;
use crate::tests::form::Form;

/// A strip of square metres along `x`, each of the material it is listed with. Neighbours share their edge's vertices,
/// as a level's faces of different materials do, and the runs differ in length, so the meshes are built in another
/// order than the materials': solid ones absent from the test library, a bush, a pond and an acid field.
pub(crate) fn create_strip() -> LevelCformGeometry {
  const SQUARES: [u16; 14] = [
    Form::SOLID,
    1,
    1,
    2,
    2,
    2,
    Form::BUSH,
    Form::WATER,
    Form::WATER,
    Form::ACID,
    1,
    Form::SOLID,
    2,
    Form::BUSH,
  ];
  let vertices: Vec<Vector3d<f32>> = (0..=SQUARES.len())
    .flat_map(|column| [0.0, 1.0].map(|z| Vector3d::new(column as f32, 0.0, z)))
    .collect();
  let faces: Vec<LevelCformFace> = SQUARES
    .iter()
    .enumerate()
    .flat_map(|(column, &material)| {
      let [near, far, next_near, next_far] = [0, 1, 2, 3].map(|corner| (column * 2 + corner) as u32);

      [[near, far, next_far], [near, next_far, next_near]].map(|corners| LevelCformFace {
        vertices: corners,
        material,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      })
    })
    .collect();

  LevelCformGeometry::new(vertices, faces).expect("a valid strip")
}

/// The bytes Jolt saves of each of `level`'s shapes, `None` for one the level has not.
pub(crate) fn save_shapes(level: &PhysicsLevel) -> [Option<Vec<u8>>; 3] {
  [
    Some(&*level.shape),
    level.passable_shape.as_ref(),
    level.injurious_shape.as_ref(),
  ]
  .map(|shape| shape.map(|shape| shape.save_binary_state().expect("saved")))
}

#[test]
fn builds_the_same_level_whatever_the_pool() {
  let geometry: LevelCformGeometry = create_strip();
  let build = |workers: usize| {
    create_test_pool(workers).install(|| PhysicsLevel::of_cform(&geometry, &Form::create_materials()).expect("a level"))
  };
  let alone: PhysicsLevel = build(1);
  let shared: PhysicsLevel = build(4);

  assert!(
    save_shapes(&alone).iter().all(Option::is_some),
    "every kind of shape built"
  );
  assert_eq!(
    save_shapes(&alone),
    save_shapes(&shared),
    "the same shapes on one worker and on four"
  );
  assert_eq!(
    (alone.get_passable(), alone.get_dropped()),
    (shared.get_passable(), shared.get_dropped())
  );
}

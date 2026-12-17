use xrf_math::glam::Vec3A;
use xrf_math::simd::{Level, dispatch};

use crate::ray::slab_entries::SlabEntries;
use crate::ray::slab_ray::SlabRay;

/// Where a ray enters the box from `low` to `high`, held in every other lane, with boxes far beside it between.
fn enter(origin: [f32; 3], direction: [f32; 3], reach: f32, low: [f32; 3], high: [f32; 3]) -> Option<f32> {
  let planes: [[[f32; 8]; 2]; 3] = std::array::from_fn(|axis| {
    [low, high].map(|corner| {
      std::array::from_fn(|slot| {
        if slot % 2 == 0 {
          corner[axis]
        } else {
          corner[axis] + 1_000.0
        }
      })
    })
  });
  let ray: SlabRay = SlabRay::new(Vec3A::from(origin), Vec3A::from(direction));
  let SlabEntries { reached, distances } = dispatch!(Level::new(), simd => ray.get_entries(simd, &planes, reach));

  assert!(
    matches!(reached, 0 | 0b0101_0101),
    "each lane answers for its own box: {reached:b}"
  );

  (reached != 0).then(|| distances[0])
}

fn reaches_unit_box(origin: [f32; 3], direction: [f32; 3], reach: f32) -> bool {
  enter(origin, direction, reach, [0.0; 3], [1.0; 3]).is_some()
}

#[test]
fn reaches_a_box_along_its_axes_and_misses_one_beside_them() {
  assert!(reaches_unit_box([0.5, 0.5, -1.0], [0.0, 0.0, 1.0], 5.0));
  assert!(!reaches_unit_box([0.5, 0.5, -1.0], [0.0, 0.0, 1.0], 0.5));
  assert!(!reaches_unit_box([1.5, 0.5, -1.0], [0.0, 0.0, 1.0], 5.0));
  assert!(!reaches_unit_box([0.5, 0.5, -1.0], [0.0, 0.0, -1.0], 5.0));
}

#[test]
fn reaches_a_box_along_a_face_from_an_origin_on_its_plane() {
  assert!(reaches_unit_box([0.0, 0.5, -1.0], [0.0, 0.0, 1.0], 5.0));
  assert!(reaches_unit_box([1.0, 0.5, -1.0], [0.0, 0.0, 1.0], 5.0));
  assert!(
    reaches_unit_box([1.0, 0.5, -1.0], [-0.0, 0.0, 1.0], 5.0),
    "a minus zero as well"
  );
  assert!(
    reaches_unit_box([1.0, 1.0, -1.0], [0.0, 0.0, 1.0], 5.0),
    "along an edge"
  );
  assert!(!reaches_unit_box([1.0001, 0.5, -1.0], [0.0, 0.0, 1.0], 5.0));
}

#[test]
fn reaches_a_box_of_no_depth() {
  let enter_floor = |reach: f32| enter([0.5, 2.0, 0.5], [0.0, -1.0, 0.0], reach, [0.0, 1.0, 0.0], [1.0; 3]);

  assert_eq!(enter_floor(5.0), Some(1.0));
  assert_eq!(enter_floor(1.0), Some(1.0), "at the reach exactly");
  assert_eq!(enter_floor(0.99), None);
}

#[test]
fn enters_a_box_holding_its_origin_at_the_origin() {
  assert_eq!(
    enter([0.5, 0.5, 0.5], [0.3, -0.4, 0.866], 0.01, [0.0; 3], [1.0; 3]),
    Some(0.0)
  );
}

use std::cell::RefCell;

use xrf_geometry::{BvhTracer, Ray, TraceHit, Triangle};
use xrf_math::glam::Vec3;

use crate::ray::ray_rules::RayRules;
use crate::ray::ray_transmission::RayTransmission;

/// Floors at `heights`, two faces each, the faces of floor `n` numbered `2n` and `2n + 1`.
fn floors(heights: &[f32]) -> BvhTracer {
  BvhTracer::of_triangles(
    heights
      .iter()
      .flat_map(|height| {
        let [a, b, c, d] = [
          Vec3::new(-5.0, *height, -5.0),
          Vec3::new(5.0, *height, -5.0),
          Vec3::new(5.0, *height, 5.0),
          Vec3::new(-5.0, *height, 5.0),
        ];

        [Triangle::new([a, d, c]), Triangle::new([a, c, b])]
      })
      .collect(),
  )
}

fn down() -> Ray {
  Ray::new(Vec3::new(1.0, 10.0, 2.0), Vec3::NEG_Y, 20.0)
}

#[test]
fn multiplies_the_light_each_face_lets_through() {
  let tracer: BvhTracer = floors(&[0.0, 2.0, 4.0]);

  assert_eq!(
    RayRules::LEVEL.trace(&tracer, &down(), |_| 0.5),
    RayTransmission {
      transmittance: 0.75 * 0.75 * 0.75,
      occluder: None,
    }
  );
  assert_eq!(
    RayRules::LEVEL.trace(&tracer, &Ray::new(Vec3::new(1.0, 10.0, 2.0), Vec3::Y, 20.0), |_| 1.0),
    RayTransmission {
      transmittance: 1.0,
      occluder: None,
    },
    "no face lies above the origin"
  );
}

#[test]
fn ends_the_walk_at_the_face_stopping_the_light_whole() {
  let tracer: BvhTracer = floors(&[0.0, 2.0, 4.0]);
  let visited: RefCell<Vec<u32>> = RefCell::new(Vec::new());
  // The middle floor stops the light whole; the others dim it.
  let transmission: RayTransmission = RayRules::LEVEL.trace(&tracer, &down(), |hit: &TraceHit| {
    visited.borrow_mut().push(hit.face);

    if hit.face / 2 == 1 { 1.0 } else { 0.5 }
  });
  let visited: Vec<u32> = visited.into_inner();

  assert_eq!(transmission.transmittance, 0.0);
  assert_eq!(transmission.occluder.map(|face| face / 2), Some(1));
  assert_eq!(
    visited.last().copied(),
    transmission.occluder,
    "no face is visited past it"
  );
}

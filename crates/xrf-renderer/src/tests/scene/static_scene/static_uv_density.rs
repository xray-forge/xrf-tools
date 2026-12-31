use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{StaticGeometryWords, VertexLayout};

use crate::scene::static_scene::geometry::static_uv_density::StaticUvDensity;

fn measure(triangles: &[[(Vec3, Vec2); 3]]) -> Option<Vec2> {
  let mut words: Vec<u32> = Vec::new();

  for (position, uv) in triangles.iter().flatten() {
    let mut vertex: Vec<u32> = vec![0; VertexLayout::STRIDE as usize];

    for axis in 0..3 {
      vertex[VertexLayout::POSITION + axis] = position[axis].to_bits();
    }

    vertex[VertexLayout::UV] = uv.x.to_bits();
    vertex[VertexLayout::EXTRA] = uv.y.to_bits();
    words.extend(vertex);
  }

  let indices: Vec<u32> = (0..triangles.len() as u32 * 3).collect();
  let count: u32 = indices.len() as u32;

  StaticUvDensity::measure(VertexLayout::Model, &StaticGeometryWords { words, indices }, 0, count)
}

fn lay(size: Vec2, uv: Vec2) -> [(Vec3, Vec2); 3] {
  [
    (Vec3::ZERO, Vec2::ZERO),
    (Vec3::X * size.x, Vec2::X * uv.x),
    (Vec3::Z * size.y, Vec2::Y * uv.y),
  ]
}

fn assert_near(measured: Option<Vec2>, expected: Vec2) {
  let measured: Vec2 = measured.expect("a density");

  assert!((measured - expected).abs().max_element() < 1e-4, "{measured}");
}

#[test]
fn measures_each_coordinate_by_metre() {
  assert_near(
    measure(&[lay(Vec2::new(2.0, 1.0), Vec2::new(1.0, 1.5))]),
    Vec2::new(0.5, 1.5),
  );
}

// The most stretched triangle shows its texture the largest, so it needs the finest mip.
#[test]
fn takes_the_least_of_the_triangles() {
  assert_near(
    measure(&[lay(Vec2::ONE, Vec2::splat(4.0)), lay(Vec2::ONE, Vec2::splat(0.5))]),
    Vec2::splat(0.5),
  );
}

#[test]
fn a_triangle_without_an_area_shows_no_detail() {
  assert_eq!(measure(&[lay(Vec2::new(1.0, 0.0), Vec2::ONE)]), None);
  assert_eq!(measure(&[lay(Vec2::ONE, Vec2::new(1.0, 0.0))]), None);
}

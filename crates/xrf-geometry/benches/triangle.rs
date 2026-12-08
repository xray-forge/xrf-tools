//! What one triangle costs, the unit every tracer query and every face check repeats: a ray crossing tested from the
//! front or from either side, a normal, and the area a build refuses a face by.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_geometry::{FaceArea, Facing, Ray, Triangle};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

fn bench_triangle(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("triangle");
  let triangle: Triangle = Triangle::new([
    Vec3::new(-1.0, 0.0, -1.0),
    Vec3::new(0.0, 0.0, 1.0),
    Vec3::new(1.0, 0.0, -1.0),
  ]);
  let down: Ray = Ray::new(Vec3::new(0.1, 2.0, 0.0), Vec3::NEG_Y, 5.0);
  let beside: Ray = Ray::new(Vec3::new(3.0, 2.0, 0.0), Vec3::NEG_Y, 5.0);
  let corners: [Vector3d; 3] = [
    Vector3d::new(-1.0, 0.0, -1.0),
    Vector3d::new(0.0, 0.0, 1.0),
    Vector3d::new(1.0, 0.0, -1.0),
  ];

  assert!(triangle.cross(&down, Facing::Front).is_some());
  assert!(triangle.cross(&beside, Facing::Both).is_none());

  group.bench_function("cross/front/hit", |bencher| {
    bencher.iter(|| black_box(&triangle).cross(black_box(&down), Facing::Front));
  });
  group.bench_function("cross/front/miss", |bencher| {
    bencher.iter(|| black_box(&triangle).cross(black_box(&beside), Facing::Front));
  });
  group.bench_function("cross/both/hit", |bencher| {
    bencher.iter(|| black_box(&triangle).cross(black_box(&down), Facing::Both));
  });
  group.bench_function("get_normal", |bencher| {
    bencher.iter(|| black_box(&triangle).get_normal());
  });
  group.bench_function("face_area/is_enough", |bencher| {
    bencher.iter(|| FaceArea::is_enough(black_box(&corners)));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_triangle
}
criterion_main!(benches);

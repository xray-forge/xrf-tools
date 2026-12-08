//! What placing costs a call: matrix and affine products, inverses, rotations, and boxes grown, merged and placed.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::{Aabb, Affine3d, Matrix4x4, Quaternion, Vector3d};

/// Inputs per group, each a call.
const COUNT: usize = 4_096;

/// Points per box: a large mesh's vertex count.
const BOX_POINTS: usize = 65_536;

/// Points per small box, as a mesh part bounds its few vertices.
const SMALL_BOX_POINTS: usize = 16;

/// Calls `call` on every item, keeping each result from being optimised away.
fn each<T, R>(items: &[T], call: impl Fn(&T) -> R) {
  for item in black_box(items) {
    black_box(call(item));
  }
}

fn angles(index: usize) -> Vector3d {
  let value: f32 = index as f32;

  Vector3d::new((value * 0.013).sin(), value * 0.0071, (value * 0.029).cos())
}

/// Rotated and moved placements, as scene objects and bones hold them.
fn placements() -> Vec<Affine3d> {
  (0..COUNT)
    .map(|index| Affine3d::from_xyz(&angles(index)).with_translation(Vector3d::new(index as f32, 2.0, -(index as f32))))
    .collect()
}

fn points(count: usize) -> Vec<Vector3d> {
  (0..count)
    .map(|index| {
      let value: f32 = index as f32;

      Vector3d::new((value * 0.37).sin() * 50.0, value * 0.001, (value * 0.23).cos() * 50.0)
    })
    .collect()
}

fn bench_matrix(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("transforms/matrix");
  let matrices: Vec<Matrix4x4> = placements().iter().map(Matrix4x4::from).collect();
  let parent: Matrix4x4 = Matrix4x4::from(&Affine3d::from_xyz(&angles(7)));
  let points: Vec<Vector3d> = points(COUNT);

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("multiply", |bencher| {
    bencher.iter(|| each(&matrices, |matrix| parent.multiply(matrix)));
  });
  group.bench_function("multiply_affine", |bencher| {
    bencher.iter(|| each(&matrices, |matrix| parent.multiply_affine(matrix)));
  });
  group.bench_function("invert_affine", |bencher| {
    bencher.iter(|| each(&matrices, Matrix4x4::invert_affine));
  });
  group.bench_function("transform_point", |bencher| {
    bencher.iter(|| each(&points, |point| parent.transform_point(point)));
  });
  group.finish();
}

fn bench_affine(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("transforms/affine");
  let placements: Vec<Affine3d> = placements();
  let parent: Affine3d = Affine3d::from_xyz(&angles(7));
  let rotations: Vec<Quaternion> = placements.iter().map(Affine3d::get_rotation).collect();
  let angles: Vec<Vector3d> = (0..COUNT).map(angles).collect();
  let points: Vec<Vector3d> = points(COUNT);

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("compose", |bencher| {
    bencher.iter(|| each(&placements, |placement| parent.compose(placement)));
  });
  group.bench_function("transform_point", |bencher| {
    bencher.iter(|| each(&points, |point| parent.transform_point(point)));
  });
  group.bench_function("from_xyz", |bencher| {
    bencher.iter(|| each(&angles, Affine3d::from_xyz));
  });
  group.bench_function("get_xyz", |bencher| {
    bencher.iter(|| each(&placements, Affine3d::get_xyz));
  });
  group.bench_function("get_rotation", |bencher| {
    bencher.iter(|| each(&placements, Affine3d::get_rotation));
  });
  group.bench_function("from_rotation", |bencher| {
    bencher.iter(|| each(&rotations, Affine3d::from_rotation));
  });
  group.bench_function("inverse_rigid", |bencher| {
    bencher.iter(|| each(&placements, Affine3d::inverse_rigid));
  });
  group.finish();
}

fn bench_aabb(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("transforms/aabb");
  let points: Vec<Vector3d> = points(BOX_POINTS);
  let boxes: Vec<Aabb> = points
    .chunks(SMALL_BOX_POINTS)
    .map(|chunk| Aabb::from_points(chunk).expect("a chunk of points"))
    .collect();
  let placement: Matrix4x4 = Matrix4x4::from(&placements()[11]);

  group.throughput(Throughput::Elements(BOX_POINTS as u64));
  group.bench_function("from_points", |bencher| {
    bencher.iter(|| Aabb::from_points(black_box(&points)));
  });
  group.throughput(Throughput::Elements(boxes.len() as u64));
  group.bench_function("merge", |bencher| {
    bencher.iter(|| {
      black_box(&boxes)
        .iter()
        .fold(boxes[0], |merged, other| merged.merge(other))
    });
  });
  group.bench_function("transform", |bencher| {
    bencher.iter(|| each(&boxes, |bounds| bounds.transform(&placement)));
  });
  group.finish();
}

criterion_group!(benches, bench_matrix, bench_affine, bench_aabb);
criterion_main!(benches);

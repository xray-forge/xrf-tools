//! What the vector math costs a call: normalising, the AI node's compressed normal and packed height, and the LTX
//! text form.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::{Aabb, AiNodePosition, Vector3d};

/// Vectors per group, each a call.
const COUNT: usize = 4_096;

/// The level's AI map box and patch size the node positions pack against.
const NODE_BOUNDS: Aabb = Aabb {
  min: Vector3d::new(-500.0, -20.0, -500.0),
  max: Vector3d::new(500.0, 80.0, 500.0),
};
const PATCH_SIZE: f32 = 0.7;

/// Calls `call` on every item, keeping each result from being optimised away.
fn each<T, R>(items: &[T], call: impl Fn(&T) -> R) {
  for item in black_box(items) {
    black_box(call(item));
  }
}

/// Directions of every length the level compiler normalises: unit-ish sums of face normals.
fn directions() -> Vec<Vector3d> {
  (0..COUNT)
    .map(|index| {
      let value: f32 = index as f32;

      Vector3d::new(
        (value * 0.37).sin(),
        (value * 0.11).cos() + 0.5,
        (value * 0.23).sin() * 2.0,
      )
    })
    .collect()
}

fn bench_normalize(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/normalize");
  let directions: Vec<Vector3d> = directions();
  // Short enough that `exact_normalize` divides by the largest component first.
  let short: Vec<Vector3d> = directions.iter().map(|direction| direction * 1e-4).collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("normalize", |bencher| {
    bencher.iter(|| each(&directions, Vector3d::normalize));
  });
  group.bench_function("normalize_safe", |bencher| {
    bencher.iter(|| each(&directions, Vector3d::normalize_safe));
  });
  group.bench_function("exact_normalize", |bencher| {
    bencher.iter(|| each(&directions, Vector3d::exact_normalize));
  });
  group.bench_function("exact_normalize_short", |bencher| {
    bencher.iter(|| each(&short, Vector3d::exact_normalize));
  });
  group.finish();
}

fn bench_compressed_normal(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/compressed_normal");
  // Every packed value, as a level's AI nodes may hold any of them.
  let packed: Vec<u16> = (0..=u16::MAX).collect();
  let directions: Vec<Vector3d> = directions();

  group.throughput(Throughput::Elements(packed.len() as u64));
  group.bench_function("decompress", |bencher| {
    bencher.iter(|| each(&packed, |packed| Vector3d::from_compressed_normal(*packed)));
  });
  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("compress", |bencher| {
    bencher.iter(|| each(&directions, |direction| direction.to_compressed_normal()));
  });
  group.finish();
}

fn bench_node_position(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/ai_node_position");
  let points: Vec<Vector3d> = directions().iter().map(|direction| direction * 200.0).collect();
  let packed: Vec<AiNodePosition> = points
    .iter()
    .map(|point| AiNodePosition::pack(point, PATCH_SIZE, &NODE_BOUNDS))
    .collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("pack", |bencher| {
    bencher.iter(|| each(&points, |point| AiNodePosition::pack(point, PATCH_SIZE, &NODE_BOUNDS)));
  });
  group.bench_function("unpack", |bencher| {
    bencher.iter(|| each(&packed, |position| position.unpack(PATCH_SIZE, &NODE_BOUNDS)));
  });
  group.finish();
}

fn bench_text(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/text");
  let vectors: Vec<Vector3d> = directions().iter().map(|direction| direction * 123.456).collect();
  let texts: Vec<String> = vectors.iter().map(Vector3d::to_string).collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("display", |bencher| {
    bencher.iter(|| each(&vectors, Vector3d::to_string));
  });
  group.bench_function("parse", |bencher| {
    bencher.iter(|| each(&texts, |text| text.parse::<Vector3d>()));
  });
  group.finish();
}

criterion_group!(
  benches,
  bench_normalize,
  bench_compressed_normal,
  bench_node_position,
  bench_text
);
criterion_main!(benches);

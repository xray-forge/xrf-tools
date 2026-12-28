//! Cost per call of the vector math: normalising, the AI node's packed normal, and the LTX text form.

use xrf_bench::{BenchCalls, Criterion, Throughput, bench_main};
use xrf_math::Vector3d;

/// Vectors per group, one call each.
const COUNT: usize = 4_096;

/// Returns directions of the lengths the level compiler normalises: sums of face normals.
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
    bencher.iter(|| BenchCalls::run_each(&directions, Vector3d::normalize));
  });
  group.bench_function("normalize_safe", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&directions, Vector3d::normalize_safe));
  });
  group.bench_function("exact_normalize", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&directions, Vector3d::exact_normalize));
  });
  group.bench_function("exact_normalize_short", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&short, Vector3d::exact_normalize));
  });
  group.finish();
}

fn bench_compressed_normal(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/compressed_normal");
  // Every packed value, since a level's AI nodes may hold any of them.
  let packed: Vec<u16> = (0..=u16::MAX).collect();
  let directions: Vec<Vector3d> = directions();

  group.throughput(Throughput::Elements(packed.len() as u64));
  group.bench_function("decompress", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&packed, |packed| Vector3d::from_compressed_normal(*packed)));
  });
  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("compress", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&directions, |direction| direction.to_compressed_normal()));
  });
  group.finish();
}

fn bench_text(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("vectors/text");
  let vectors: Vec<Vector3d> = directions().iter().map(|direction| direction * 123.456).collect();
  let texts: Vec<String> = vectors.iter().map(Vector3d::to_string).collect();

  group.throughput(Throughput::Elements(COUNT as u64));
  group.bench_function("display", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&vectors, Vector3d::to_string));
  });
  group.bench_function("parse", |bencher| {
    bencher.iter(|| BenchCalls::run_each(&texts, |text| text.parse::<Vector3d>()));
  });
  group.finish();
}

bench_main!(bench_normalize, bench_compressed_normal, bench_text);

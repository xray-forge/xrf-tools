//! What fitting costs as an object's flush box and a level's portals are fitted: the outline of an object's points
//! projected on a plane, 3,240 of them, and the axes of their spread.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_geometry::{ConvexHull2d, SymmetricEigen};
use xrf_math::glam::DVec2;

const POINTS: usize = 3_240;

fn points() -> Vec<DVec2> {
  (0..POINTS)
    .map(|index| {
      let angle: f64 = index as f64 * 0.618_033_988_7 * std::f64::consts::TAU;
      let radius: f64 = (index as f64 / POINTS as f64).sqrt();

      DVec2::new(angle.cos() * radius * 2.0, angle.sin() * radius)
    })
    .collect()
}

fn bench_fit(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("fit");
  let points: Vec<DVec2> = points();
  let covariance: [[f64; 3]; 3] = [[4.0, 1.2, 0.3], [1.2, 2.0, 0.5], [0.3, 0.5, 1.0]];

  assert!(ConvexHull2d::of(&points).len() > 8, "the outline has corners");

  group.throughput(Throughput::Elements(POINTS as u64));
  group.bench_function("convex_hull_2d", |bencher| {
    bencher.iter(|| ConvexHull2d::of(black_box(&points)));
  });

  group.throughput(Throughput::Elements(1));
  group.bench_function("symmetric_eigen", |bencher| {
    bencher.iter(|| SymmetricEigen::of(black_box(covariance)));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_fit
}
criterion_main!(benches);

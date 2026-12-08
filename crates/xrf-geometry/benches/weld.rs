//! What welding a level's points costs, once for each corner placed as a level's parts are built and as its vertices
//! are lit: every corner of a 128 by 128 cell ground, six a cell, onto its 16,641 points.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_geometry::PointWelder;
use xrf_math::Vector3d;

const CELLS: usize = 128;

fn corners() -> Vec<Vector3d> {
  let at = |x: usize, z: usize| {
    let (x, z) = (x as f32 * 0.5, z as f32 * 0.5);

    Vector3d::new(x, (x * 0.3).sin() + (z * 0.2).cos(), z)
  };
  let mut corners: Vec<Vector3d> = Vec::with_capacity(CELLS * CELLS * 6);

  for x in 0..CELLS {
    for z in 0..CELLS {
      corners.extend([
        at(x, z),
        at(x + 1, z + 1),
        at(x + 1, z),
        at(x, z),
        at(x, z + 1),
        at(x + 1, z + 1),
      ]);
    }
  }

  corners
}

fn weld(corners: &[Vector3d]) -> PointWelder {
  let mut welder: PointWelder = PointWelder::default();

  for corner in corners {
    black_box(welder.weld(corner));
  }

  welder
}

fn bench_weld(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("weld/point_welder");
  let corners: Vec<Vector3d> = corners();

  assert_eq!(weld(&corners).get_points().len(), (CELLS + 1) * (CELLS + 1));

  group.throughput(Throughput::Elements(corners.len() as u64));
  group.bench_function("weld", |bencher| {
    bencher.iter(|| weld(black_box(&corners)));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_weld
}
criterion_main!(benches);

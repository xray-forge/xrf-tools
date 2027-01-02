//! CPU time of deriving heights from a normal map (`HeightField::integrate_normals`), on one thread and cut as
//! a load cuts it.
//!
//! The relief is a sum of tiling waves, from a few across the texture to a few texels long. The textures are 2048
//! texels a side, the largest normal map a load meets, and a common 512.

use std::f32::consts::TAU;
use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, Throughput, bench_main};
use xrf_renderer_scene::HeightField;

/// Texels a side of each texture.
const SIDES: [usize; 2] = [2048, 512];

/// Waves of the relief: the number across the texture and down it, and the steepness of each.
const WAVES: [(f32, f32, f32); 4] = [
  (9.0, 4.0, 0.3),
  (5.0, 17.0, 0.25),
  (31.0, 23.0, 0.2),
  (120.0, 90.0, 0.1),
];

/// Returns the tangent space normals of the relief over a texture `side` texels a side.
fn normals(side: usize) -> Vec<[f32; 3]> {
  (0..side * side)
    .map(|index| {
      let (across, down): (f32, f32) = ((index % side) as f32 / side as f32, (index / side) as f32 / side as f32);
      let (slope_x, slope_y): (f32, f32) = WAVES.iter().fold((0.0, 0.0), |(x, y), (waves_x, waves_y, steepness)| {
        let slope: f32 = steepness * (TAU * (across * waves_x + down * waves_y)).cos();
        let length: f32 = waves_x.hypot(*waves_y);

        (x + slope * waves_x / length, y + slope * waves_y / length)
      });
      let length: f32 = (slope_x * slope_x + slope_y * slope_y + 1.0).sqrt();

      [-slope_x / length, -slope_y / length, 1.0 / length]
    })
    .collect()
}

fn bench(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("height_field");

  group.sample_size(10);

  for side in SIDES {
    let normals: Vec<[f32; 3]> = normals(side);
    let cut: (f32, f32) = (
      HeightField::NORMAL_MAP_LOW_CUT,
      side as f32 / HeightField::NORMAL_MAP_GRAIN_TEXELS,
    );
    let heights: Vec<f32> = HeightField::integrate_normals(side, side, &normals, cut);

    assert!(
      heights.iter().any(|height| *height > 0.1) && heights.iter().any(|height| *height < -0.1),
      "the normals raise relief"
    );
    group.throughput(Throughput::Elements((side * side) as u64));
    group.bench_function(BenchmarkId::new("integrate_normals", side), |bencher| {
      bencher.iter(|| black_box(HeightField::integrate_normals(side, side, black_box(&normals), cut)));
    });
  }

  group.finish();
}

bench_main!(bench);

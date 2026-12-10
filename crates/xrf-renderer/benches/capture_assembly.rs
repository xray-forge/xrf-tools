//! What putting a level map's tile and a cubemap's face into their picture costs the thread a capture is gathered on,
//! over drawings made here: reduced by Lanczos where they were drawn larger, and cut from the margin drawn past a tile.
//!
//! A tile is placed at [`TILE`] map pixels a side, a quarter of the area of the largest a capture asks, and a face at
//! [`FACE`], each at every supersampling that draws it a different way: as it is, twice and four times over.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_math::glam::Vec3;
use xrf_renderer::{CubeAssembly, CubeFace, MapAssembly, MapTile};
use xrf_renderer_contract::{RenderCapture, RenderRect};

/// Map pixels a tile is placed at on a side, and those drawn past each side of it.
const TILE: u32 = 1024;
const MARGIN: u32 = 64;

/// Pixels a cubemap's face is placed at on a side.
const FACE: u32 = 512;

/// What was drawn of `width` by `height` pixels: a gradient per channel under a hashed byte of noise, so a filter meets
/// edges everywhere.
fn draw((width, height): (u32, u32)) -> RenderCapture {
  let pixels: Vec<u8> = (0..height)
    .flat_map(|y| {
      (0..width).flat_map(move |x| {
        let noise: u32 = (x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77)).wrapping_mul(0xC2B2_AE3D) >> 27;

        [
          (x * 220 / width + noise) as u8,
          (y * 220 / height + noise) as u8,
          ((x + y) * 220 / (width + height) + noise) as u8,
          255,
        ]
      })
    })
    .collect();

  RenderCapture {
    width,
    height,
    pixels,
    frame: 0,
  }
}

fn tile(supersampling: u32) -> MapTile {
  MapTile {
    placed: RenderRect {
      x: 0,
      y: 0,
      width: TILE,
      height: TILE,
    },
    margin: MARGIN,
    supersampling,
    min_x: 0.0,
    max_x: 1.0,
    min_z: 0.0,
    max_z: 1.0,
    bottom: 0.0,
    top: 1.0,
    is_grassed: false,
  }
}

fn face(supersampling: u32) -> CubeFace {
  CubeFace {
    index: 4,
    position: Vec3::ZERO,
    near: 0.1,
    far: 100.0,
    size: FACE,
    supersampling,
  }
}

fn bench(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("capture_assembly");

  group.sample_size(10).measurement_time(Duration::from_secs(3));

  for supersampling in [1, 2, 4] {
    let tile: MapTile = tile(supersampling);
    let drawn: RenderCapture = draw(tile.get_drawn_size());

    group.throughput(Throughput::Bytes(drawn.pixels.len() as u64));
    group.bench_function(BenchmarkId::new("map_tile", supersampling), |bencher| {
      let mut assembly: MapAssembly = MapAssembly::new(TILE, TILE);

      bencher.iter_batched(
        || drawn.clone(),
        |drawn| {
          assembly
            .place(&tile, black_box(drawn))
            .expect("the tile fits what was drawn");
        },
        BatchSize::PerIteration,
      );
      assert!(
        assembly.finish().pixels().all(|pixel| pixel.0[3] == u8::MAX),
        "the tile fills the map"
      );
    });

    let face: CubeFace = face(supersampling);
    let drawn: RenderCapture = draw(face.get_drawn_size());

    group.throughput(Throughput::Bytes(drawn.pixels.len() as u64));
    group.bench_function(BenchmarkId::new("cube_face", supersampling), |bencher| {
      let mut assembly: CubeAssembly = CubeAssembly::new(FACE);

      bencher.iter_batched(
        || drawn.clone(),
        |drawn| {
          assembly
            .place(&face, black_box(drawn))
            .expect("the face fits what was drawn");
        },
        BatchSize::PerIteration,
      );
      assert_eq!(
        assembly.finish().pixels().filter(|pixel| pixel.0[3] == u8::MAX).count(),
        (FACE * FACE) as usize,
        "the face fills its place in the cross"
      );
    });
  }

  group.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);

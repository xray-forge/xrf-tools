//! What a lightmap chart costs the CPU besides its light, over charts made here.
//!
//! - **Points.** `LightChartScene::get_points` gives each texel of a rolling ground's chart the points it is lit at,
//!   four samples a texel over 128 faces. The largest chart is shared between the workers; the small one is one
//!   thread's.
//!
//! Then once its points are lit, half of each chart lit, below its diagonal, as a triangle's chart is, by light that
//! varies from texel to texel:
//!
//! - **Borders.** `LightmapLayer::fill_borders` fills the unlit half ring by ring.
//! - **Resampling.** `LightmapResampler` takes the chart to half its width and back, as a chart is tried at a smaller
//!   size.
//!
//! Each at the largest side a chart takes and at a common small one.
//!
//! - **Packing.** `LightmapPage` is offered 4,000 charts of 6 to 69 texels a side, squares and wedges, larger first,
//!   far more than it holds, so most searches end on a page nearly full, as a level's do.

use std::cmp::Reverse;
use std::hint::black_box;

use xrf_bench::{BatchSize, BenchmarkId, Criterion, Throughput, bench_main};
use xrf_geometry::FaceArea;
use xrf_level_compiler::{
  GeometryFace, GeometryMesh, GeometryNormals, LightChart, LightChartScene, LightColor, LightmapLayer, LightmapPage,
  LightmapResampler,
};
use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector2d, Vector3d};

/// Texels a side: the most a chart takes, and a common small chart's.
const SIDES: [u32; 2] = [510, 32];

/// Quads a side of the ground a chart's points are made over, and the samples a texel takes, xrLC's count unless
/// a level asks for 1 or 9.
const GROUND: u32 = 8;
const SAMPLES: u32 = 4;

/// The charts a page is offered.
const CHARTS: u32 = 4_000;

/// The texels a chart takes on a page: each row's first and last.
struct Mask {
  width: u32,
  rows: Vec<Option<(u32, u32)>>,
}

/// Every chart a page is offered, larger first.
fn masks() -> Vec<Mask> {
  let mut masks: Vec<Mask> = (0..CHARTS)
    .map(|chart| {
      let seed: u32 = chart.wrapping_mul(2_654_435_761);
      let (width, height) = (6 + (seed >> 8) % 64, 6 + (seed >> 16) % 64);
      let rows: Vec<Option<(u32, u32)>> = (0..height)
        .map(|row| {
          Some(if chart % 2 == 0 {
            (0, width - 1)
          } else {
            (0, row * (width - 1) / (height - 1))
          })
        })
        .collect();

      Mask { width, rows }
    })
    .collect();

  masks.sort_by_key(|mask| Reverse(mask.width as usize * mask.rows.len()));

  masks
}

/// How many of `masks` a page takes, each at the first place it fits.
fn pack(masks: &[Mask]) -> usize {
  let mut page: LightmapPage = LightmapPage::default();

  masks
    .iter()
    .filter(|Mask { width, rows }| {
      let place: Option<(u32, u32)> = page.find(rows, *width, 0);

      if let Some((x, y)) = place {
        page.take(rows, x, y);
      }

      place.is_some()
    })
    .count()
}

/// Ground rolling gently enough to be one chart, two faces a quad.
fn ground() -> GeometryMesh {
  let side: u32 = GROUND + 1;
  let vertices: Vec<Vector3d> = (0..side * side)
    .map(|index| {
      let (x, z): (f32, f32) = ((index / side) as f32, (index % side) as f32);

      Vector3d::new(x, (x * 0.7).sin() * (z * 0.9).cos() * 0.2, z)
    })
    .collect();
  let faces: Vec<GeometryFace> = (0..GROUND * GROUND)
    .flat_map(|quad| {
      let corner: u32 = quad / GROUND * side + quad % GROUND;

      [
        [corner, corner + 1, corner + side],
        [corner + 1, corner + side + 1, corner + side],
      ]
    })
    .map(|vertices| GeometryFace {
      vertices,
      texture_coordinates: [Vector2d::new(0.0, 0.0); 3],
      material: 0,
      game_material: 0,
      smoothing: 0,
      source: 0,
    })
    .collect();

  GeometryMesh {
    bounds: Aabb::from_points(&vertices).expect("the ground has vertices"),
    vertices,
    faces,
  }
}

/// What `mesh`, of one lightmapped material, is cut into charts by.
fn scene<'a>(mesh: &'a GeometryMesh, normals: &'a GeometryNormals) -> LightChartScene<'a> {
  let corners: Vec<[Vector3d; 3]> = mesh.faces.iter().map(|face| face.get_corners(&mesh.vertices)).collect();

  LightChartScene {
    mesh,
    normals,
    face_normals: corners.iter().map(GeometryNormals::get_face_normal).collect(),
    areas: corners.iter().map(FaceArea::of).collect(),
    densities: vec![1.0],
    is_rendered: vec![true],
    is_lightmapped: vec![true],
    sectors: vec![0],
    pixels_per_meter: 10.0,
    jitter_samples: SAMPLES,
    smooth_angle: 75.0,
  }
}

/// A layer `side` texels a side lit below its diagonal.
fn half_lit(side: u32) -> LightmapLayer {
  let mut layer: LightmapLayer = LightmapLayer::new(side, side);

  for y in 0..side {
    for x in 0..side - y {
      let index: usize = layer.get_index(x, y);
      let light: f32 = 0.25 + (x as f32 * 0.21).sin() * (y as f32 * 0.17).cos() * 0.2;

      layer.surface[index] = LightColor {
        rgb: Vec3::new(light, light * 0.9, light * 0.8),
        hemi: light * 0.7,
        sun: light * 0.5,
      };
      layer.marker[index] = LightmapLayer::LIT;
    }
  }

  layer
}

fn bench_light(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("light");
  let mesh: GeometryMesh = ground();
  let normals: GeometryNormals = GeometryNormals::of(&mesh);
  let scene: LightChartScene<'_> = scene(&mesh, &normals);
  let charts: Vec<LightChart> = LightChart::cut(&(0..mesh.faces.len() as u32).collect::<Vec<u32>>(), &scene);

  assert_eq!(charts.len(), 1, "the ground is one chart");

  for side in SIDES {
    let points: usize = scene.get_points(&charts[0], side, side).len();

    assert!(
      points > (side * side * SAMPLES) as usize * 3 / 4,
      "the ground covers its chart: {points}"
    );
    group.throughput(Throughput::Elements(u64::from(side * side)));
    group.bench_function(BenchmarkId::new("points", side), |bencher| {
      bencher.iter(|| black_box(scene.get_points(black_box(&charts[0]), side, side)));
    });

    let layer: LightmapLayer = half_lit(side);
    let mut filled: LightmapLayer = layer.clone();

    filled.fill_borders(1);
    assert!(filled.marker.iter().filter(|marker| **marker != 0).count() > layer.marker.len() / 2);
    group.throughput(Throughput::Elements(u64::from(side * side)));
    group.bench_function(BenchmarkId::new("borders", side), |bencher| {
      bencher.iter_batched_ref(
        || layer.clone(),
        |layer| layer.fill_borders(black_box(1)),
        BatchSize::LargeInput,
      );
    });

    let packed: Vec<[u8; 4]> = filled.get_packed();

    group.bench_function(BenchmarkId::new("resample", side), |bencher| {
      bencher.iter(|| {
        let half: Vec<[u8; 4]> = LightmapResampler::Lanczos3.resample(black_box(&packed), side, side, side / 2, side);

        black_box(LightmapResampler::Cubic.resample(&half, side / 2, side, side, side))
      });
    });
  }

  let masks: Vec<Mask> = masks();
  let placed: usize = pack(&masks);

  assert!((100..masks.len()).contains(&placed), "the page fills: {placed}");
  group.sample_size(10);
  group.throughput(Throughput::Elements(u64::from(CHARTS)));
  group.bench_function("pack", |bencher| bencher.iter(|| black_box(pack(black_box(&masks)))));
  group.finish();
}

bench_main!(bench_light);

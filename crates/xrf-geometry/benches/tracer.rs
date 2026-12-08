//! What the tracers cost as a level compiles and lights: a build over a level's faces, and the queries the lighters,
//! the cover pass and the viewer run in bulk against it.
//!
//! The scene is a rolling terrain of 160 by 160 cells with 400 boxes standing on it, 56,000 faces. The rays are 65,536
//! shadow rays toward one sun from a 256 by 256 grid of points just above the ground, laid out in tiles of 16 by 16 so
//! each packet of 256 runs close together, as a planted slot's rays toward one light do; the box and line queries take
//! every fourth point.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_geometry::{BvhTracer, Facing, Ray, Tracer, Triangle, XrlcTracer};
use xrf_math::glam::Vec3;

/// Terrain cells along each axis, a metre each.
const CELLS: usize = 160;

/// Boxes standing on the terrain, along each axis.
const BOXES: usize = 20;

/// Shadow rays: tiles along each axis, and points along each axis of a tile.
const TILES: usize = 16;
const TILE: usize = 16;

/// How far a shadow ray reaches toward the sun.
const SUN_RANGE: f32 = 200.0;

fn height(x: f32, z: f32) -> f32 {
  (x * 0.11).sin() * 3.0 + (z * 0.07).cos() * 2.0 + (x * 0.031 + z * 0.023).sin() * 6.0
}

fn scene() -> Vec<Triangle> {
  let mut triangles: Vec<Triangle> = Vec::with_capacity(CELLS * CELLS * 2 + BOXES * BOXES * 12);
  let at = |x: usize, z: usize| Vec3::new(x as f32, height(x as f32, z as f32), z as f32);

  for x in 0..CELLS {
    for z in 0..CELLS {
      let (a, b, c, d) = (at(x, z), at(x + 1, z), at(x + 1, z + 1), at(x, z + 1));

      triangles.push(Triangle::new([a, c, b]));
      triangles.push(Triangle::new([a, d, c]));
    }
  }

  let step: f32 = CELLS as f32 / BOXES as f32;

  for row in 0..BOXES {
    for column in 0..BOXES {
      let (x, z) = (row as f32 * step + 2.0, column as f32 * step + 2.0);
      let low: Vec3 = Vec3::new(x, height(x, z) - 1.0, z);
      let high: Vec3 = low + Vec3::new(2.0, 3.0 + (row + column) as f32 % 5.0, 2.0);

      triangles.extend(cube(low, high));
    }
  }

  triangles
}

/// The twelve faces of the box from `low` to `high`, wound outward.
fn cube(low: Vec3, high: Vec3) -> [Triangle; 12] {
  let corner = |index: usize| {
    Vec3::new(
      if index & 1 == 0 { low.x } else { high.x },
      if index & 2 == 0 { low.y } else { high.y },
      if index & 4 == 0 { low.z } else { high.z },
    )
  };
  let quads: [[usize; 4]; 6] = [
    [0, 2, 3, 1],
    [4, 5, 7, 6],
    [0, 1, 5, 4],
    [2, 6, 7, 3],
    [0, 4, 6, 2],
    [1, 3, 7, 5],
  ];

  let mut faces: [Triangle; 12] = [Triangle::new([Vec3::ZERO; 3]); 12];

  for (index, [a, b, c, d]) in quads.into_iter().enumerate() {
    faces[index * 2] = Triangle::new([corner(a), corner(b), corner(c)]);
    faces[index * 2 + 1] = Triangle::new([corner(a), corner(c), corner(d)]);
  }

  faces
}

fn shadow_rays() -> Vec<Ray> {
  let sun: Vec3 = Vec3::new(0.3, 1.0, 0.2).normalize();
  let spacing: f32 = (CELLS - 2) as f32 / (TILES * TILE) as f32;
  let mut rays: Vec<Ray> = Vec::with_capacity(TILES * TILES * TILE * TILE);

  for tile_x in 0..TILES {
    for tile_z in 0..TILES {
      for x in 0..TILE {
        for z in 0..TILE {
          let (x, z) = (
            ((tile_x * TILE + x) as f32 + 0.5) * spacing,
            ((tile_z * TILE + z) as f32 + 0.5) * spacing,
          );

          rays.push(Ray::new(Vec3::new(x, height(x, z) + 0.05, z), sun, SUN_RANGE));
        }
      }
    }
  }

  rays
}

/// Points on the ground, as the cover pass and the viewer ask what lies around or under one.
fn ground_points() -> Vec<Vec3> {
  shadow_rays()
    .iter()
    .step_by(4)
    .map(|ray| Vec3::from(ray.origin))
    .collect()
}

fn bench_build(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("tracer/build");
  let triangles: Vec<Triangle> = scene();

  group.throughput(Throughput::Elements(triangles.len() as u64));
  group.bench_function("bvh", |bencher| {
    bencher.iter_batched(
      || triangles.clone(),
      |triangles| black_box(BvhTracer::of_triangles(triangles)),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("xrlc", |bencher| {
    bencher.iter_batched(
      || triangles.clone(),
      |triangles| black_box(XrlcTracer::of_triangles(triangles)),
      BatchSize::LargeInput,
    );
  });

  group.finish();
}

/// The queries one tracer answers over the bench's rays and points.
fn bench_queries<T: Tracer>(criterion: &mut Criterion, name: &str, tracer: &T) {
  let mut group = criterion.benchmark_group(format!("tracer/{name}"));
  let rays: Vec<Ray> = shadow_rays();
  let points: Vec<Vec3> = ground_points();
  let shaded: usize = rays.iter().filter(|ray| tracer.get_nearest_hit(ray).is_some()).count();

  assert!(
    shaded > rays.len() / 16 && shaded < rays.len(),
    "some shadow rays are blocked, not all: {shaded} of {}",
    rays.len()
  );

  group.throughput(Throughput::Elements(rays.len() as u64));
  group.bench_function("for_each_hit", |bencher| {
    bencher.iter(|| {
      let mut count: usize = 0;

      for ray in black_box(&rays) {
        tracer.for_each_hit(ray, |hit| count += hit.face as usize);
      }

      count
    });
  });
  group.bench_function("for_each_packet_hit", |bencher| {
    bencher.iter(|| {
      let mut count: usize = 0;

      tracer.for_each_packet_hit(black_box(&rays), |index, hit| count += index + hit.face as usize);

      count
    });
  });
  group.bench_function("get_nearest_hit", |bencher| {
    bencher.iter(|| {
      black_box(&rays)
        .iter()
        .filter_map(|ray| tracer.get_nearest_hit(ray))
        .count()
    });
  });
  group.bench_function("is_blocked", |bencher| {
    bencher.iter(|| black_box(&rays).iter().filter(|ray| tracer.is_blocked(ray)).count());
  });
  group.bench_function("for_each_hit_facing/both", |bencher| {
    bencher.iter(|| {
      let mut count: usize = 0;

      for ray in black_box(&rays) {
        tracer.for_each_hit_facing(ray, Facing::Both, |_| count += 1);
      }

      count
    });
  });

  group.throughput(Throughput::Elements(points.len() as u64));
  group.bench_function("for_each_face_in_box", |bencher| {
    bencher.iter(|| {
      let mut count: usize = 0;

      for point in black_box(&points) {
        tracer.for_each_face_in_box(*point, Vec3::splat(1.0), |_| count += 1);
      }

      count
    });
  });
  group.bench_function("get_face_nearest_along", |bencher| {
    bencher.iter(|| {
      black_box(&points)
        .iter()
        .filter_map(|point| tracer.get_face_nearest_along(*point, Vec3::NEG_Y, 2.0))
        .count()
    });
  });

  group.finish();
}

fn bench_tracers(criterion: &mut Criterion) {
  bench_queries(criterion, "bvh", &BvhTracer::of_triangles(scene()));
  bench_queries(criterion, "xrlc", &XrlcTracer::of_triangles(scene()));
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_build, bench_tracers
}
criterion_main!(benches);

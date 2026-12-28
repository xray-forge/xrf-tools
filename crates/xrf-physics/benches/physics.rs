//! Cost of building a level's physics, casting rays and moving characters, over a level made here.
//!
//! The level is a hilly terrain of 1,024² cells with two faces a cell, about 2 million faces as in Zaton's collision
//! form, of 40 materials of which every tenth is a passable bush. Rays are bullets fired level across the terrain;
//! characters walk across it at X-Ray's 100 Hz step.

use std::hint::black_box;

use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xray_level::{LevelCformFace, LevelCformGeometry};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerId, CharacterControllerSettings, PhysicsLevel, PhysicsWorld};

/// Cells along each side of the terrain, a metre each.
const SIDE: u32 = 1024;

/// Materials the faces use; every tenth is passable.
const MATERIALS: u16 = 40;

/// Number of rays cast in one measurement.
const RAYS: usize = 1_000;

/// Number of characters walking the terrain.
const CHARACTERS: usize = 20;

/// Flight distance of a bullet, in metres.
const REACH: f32 = 300.0;

/// X-Ray's fixed game step, in seconds.
const STEP: f32 = 0.01;

fn height(x: u32, z: u32) -> f32 {
  ((x as f32 * 0.05).sin() + (z as f32 * 0.07).cos()) * 3.0
}

fn terrain() -> LevelCformGeometry {
  let half: f32 = SIDE as f32 / 2.0;
  let side: u32 = SIDE + 1;
  let vertices: Vec<Vector3d<f32>> = (0..side * side)
    .map(|index| {
      let (x, z): (u32, u32) = (index / side, index % side);

      Vector3d::new(x as f32 - half, height(x, z), z as f32 - half)
    })
    .collect();
  let faces: Vec<LevelCformFace> = (0..SIDE * SIDE)
    .flat_map(|cell| {
      let corner: u32 = cell / SIDE * side + cell % SIDE;
      let material: u16 = (cell % u32::from(MATERIALS)) as u16;

      // Facing up.
      [
        [corner, corner + 1, corner + side],
        [corner + 1, corner + side + 1, corner + side],
      ]
      .map(|vertices| LevelCformFace {
        vertices,
        material,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      })
    })
    .collect();

  LevelCformGeometry::new(vertices, faces).expect("a terrain naming its own vertices")
}

fn materials() -> GameMtlFile {
  GameMtlFile::new(
    (0..MATERIALS)
      .map(|id| GameMtlMaterial {
        flags: if id % 10 == 9 {
          GameMtlMaterial::FLAG_PASSABLE
        } else {
          0
        },
        ..GameMtlMaterial::new(u32::from(id), format!("material_{id}"))
      })
      .collect(),
    Vec::new(),
  )
}

/// Returns the origin and direction of bullet `index`: a metre above the terrain, nearly level in a hashed direction.
/// The direction's length is the bullet's reach.
fn ray(index: usize) -> (Vec3, Vec3) {
  let hash: u32 = (index as u32).wrapping_mul(0x9E37_79B1);
  let x: u32 = hash % SIDE;
  let z: u32 = (hash >> 10) % SIDE;
  let angle: f32 = (hash >> 20) as f32 / 4096.0 * std::f32::consts::TAU;
  let half: f32 = SIDE as f32 / 2.0;

  (
    Vec3::new(x as f32 - half, height(x, z) + 1.0, z as f32 - half),
    Vec3::new(angle.cos(), -0.02, angle.sin()) * REACH,
  )
}

fn bench_physics(criterion: &mut Criterion) {
  let geometry: LevelCformGeometry = terrain();
  let materials: GameMtlFile = materials();
  let level: PhysicsLevel = PhysicsLevel::of_cform(&geometry, &materials).expect("a level");
  let world: PhysicsWorld = PhysicsWorld::with_level(&level).expect("a world");
  let rays: Vec<(Vec3, Vec3)> = (0..RAYS).map(ray).collect();
  let hits: usize = rays
    .iter()
    .map(|(origin, direction)| world.cast_level_ray(*origin, *direction).expect("a cast").len())
    .sum();

  assert!(level.get_passable() > 0, "the bushes kept apart");
  assert!(hits > 0, "the bullets hit the terrain");

  let mut group = criterion.benchmark_group("physics");

  group.sample_size(10);
  group.throughput(Throughput::Elements(geometry.get_faces().len() as u64));
  group.bench_function("level/build", |bencher| {
    bencher.iter(|| black_box(PhysicsLevel::of_cform(black_box(&geometry), &materials).expect("a level")));
  });
  group.bench_function("world/build", |bencher| {
    bencher.iter(|| black_box(PhysicsWorld::with_level(black_box(&level)).expect("a world")));
  });
  group.sample_size(100);
  group.throughput(Throughput::Elements(RAYS as u64));
  group.bench_function("ray/cast", |bencher| {
    bencher.iter(|| {
      rays
        .iter()
        .map(|(origin, direction)| world.cast_level_ray(*origin, *direction).expect("a cast").len())
        .sum::<usize>()
    });
  });
  group.throughput(Throughput::Elements(CHARACTERS as u64));
  group.bench_function("character/move", |bencher| {
    bencher.iter_batched(
      || {
        let mut walking: PhysicsWorld = PhysicsWorld::with_level(&level).expect("a world");
        let controllers: Vec<CharacterControllerId> = (0..CHARACTERS)
          .map(|index| {
            let (origin, _) = ray(index);

            walking
              .create_character(&CharacterControllerSettings::default(), origin)
              .expect("a character")
          })
          .collect();

        (walking, controllers)
      },
      |(mut walking, controllers)| {
        for (index, controller) in controllers.iter().enumerate() {
          let (_, direction) = ray(index);

          black_box(
            walking
              .move_character(
                *controller,
                Vec3::new(direction.x, 0.0, direction.z).normalize() * 3.0,
                STEP,
              )
              .expect("a move"),
          );
        }

        walking
      },
      BatchSize::PerIteration,
    );
  });
  group.finish();
}

bench_main!(bench_physics);

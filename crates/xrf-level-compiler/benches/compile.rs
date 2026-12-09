//! What a level compile's per-level passes cost, over inputs made here.
//!
//! - **Normals.** A terrain of 512² quads, 524,288 faces with every edge soft, as `build.prj` exports a level's ground:
//!   `GeometryNormals::of` groups each vertex's faces through soft edges and gives each group its normal.
//! - **AI map.** A `build.aimap` of 600² nodes, 360,000, each linked across its four sides, as the Build exports a
//!   mid-sized level: `AiMapCompiler::compile` sorts, renumbers and packs it into `level.ai`, covers left out, since
//!   they trace the ray model (recorded with xrAI's in `benchmarks/xrf-level-compiler/`).

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, BuildAimapNode, BuildAimapParams};
use xrf_level_compiler::{
  AiMapCompiler, AiMapCovers, AiMapRequest, GeometryFace, GeometryMesh, GeometryNormals, RayBackend, RayTracing,
};
use xrf_math::{Aabb, AiNodePosition, Vector2d, Vector3d};

/// Quads a side of the terrain.
const TERRAIN: u32 = 512;

/// Nodes a side of the AI map.
const NODES: u32 = 600;

/// A node's cell side, xrAI's default patch.
const PATCH: f32 = 0.7;

fn terrain() -> GeometryMesh {
  let side: u32 = TERRAIN + 1;
  let vertices: Vec<Vector3d> = (0..side * side)
    .map(|index| {
      let (x, z): (f32, f32) = ((index / side) as f32, (index % side) as f32);

      Vector3d::new(x, (x * 0.1).sin() * (z * 0.13).cos() * 2.0, z)
    })
    .collect();
  let faces: Vec<GeometryFace> = (0..TERRAIN * TERRAIN)
    .flat_map(|quad| {
      let corner: u32 = quad / TERRAIN * side + quad % TERRAIN;

      [
        [corner, corner + side, corner + 1],
        [corner + 1, corner + side, corner + side + 1],
      ]
      .map(|vertices| GeometryFace {
        vertices,
        texture_coordinates: [Vector2d::new(0.0, 0.0); 3],
        material: 0,
        game_material: 0,
        smoothing: 0,
        source: 0,
      })
    })
    .collect();
  let bounds: Aabb = Aabb::from_points(&vertices).expect("a terrain has vertices");

  GeometryMesh {
    vertices,
    faces,
    bounds,
  }
}

fn aimap() -> BuildAimapFile {
  let side: i64 = i64::from(NODES);
  let none: u32 = BuildAimapNode::NARROW_LINK_MASK;
  let index = |x: i64, z: i64| {
    if (0..side).contains(&x) && (0..side).contains(&z) {
      (x * side + z) as u32
    } else {
      none
    }
  };

  BuildAimapFile {
    version: BuildAimapFile::NARROW_LINKS_VERSION,
    bounds: Aabb {
      min: Vector3d::new(0.0, -2.0, 0.0),
      max: Vector3d::new((NODES - 1) as f32 * PATCH, 6.0, (NODES - 1) as f32 * PATCH),
    },
    params: BuildAimapParams {
      patch_size: PATCH,
      test_height: 1.0,
      can_up: 1.5,
      can_down: 4.0,
    },
    nodes: (0..side * side)
      .map(|cell| {
        let (x, z): (i64, i64) = (cell / side, cell % side);

        BuildAimapNode {
          links: [index(x - 1, z), index(x, z + 1), index(x + 1, z), index(x, z - 1)],
          plane: (4 << 13) | (1 << 7) | 79,
          position: AiNodePosition {
            x: x as i16,
            y: ((x * 37 + z * 11) % 65_536) as u16,
            z: z as i16,
          },
        }
      })
      .collect(),
  }
}

fn request(aimap: &BuildAimapFile) -> AiMapRequest<'_> {
  AiMapRequest {
    aimap,
    covers: AiMapCovers::None,
    scene: None,
    tracing: RayTracing {
      backend: RayBackend::Cpu,
      dxc: None,
      gpu: None,
    },
    replaced: None,
  }
}

fn bench_compile(criterion: &mut Criterion) {
  let mesh: GeometryMesh = terrain();
  let aimap: BuildAimapFile = aimap();

  assert_eq!(
    GeometryNormals::of(&mesh).faces.len(),
    mesh.faces.len(),
    "every face kept"
  );
  assert_eq!(
    AiMapCompiler::compile(request(&aimap), &JobHandle::inert())
      .expect("an AI map")
      .map
      .nodes
      .iter_nodes()
      .count(),
    aimap.nodes.len(),
    "every node kept"
  );

  let mut group = criterion.benchmark_group("compile");

  group.sample_size(10);
  group.throughput(Throughput::Elements(mesh.faces.len() as u64));
  group.bench_function("geometry/normals", |bencher| {
    bencher.iter(|| black_box(GeometryNormals::of(black_box(&mesh))));
  });
  group.throughput(Throughput::Elements(aimap.nodes.len() as u64));
  group.bench_function("ai/compile", |bencher| {
    bencher
      .iter(|| black_box(AiMapCompiler::compile(request(black_box(&aimap)), &JobHandle::inert()).expect("an AI map")));
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_compile
}
criterion_main!(benches);

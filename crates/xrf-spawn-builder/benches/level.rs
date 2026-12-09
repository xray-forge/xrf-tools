//! What the per-level stages of a spawn build cost, over a level made here.
//!
//! The level is a flat AI map of 600² one-metre cells, 360,000 nodes as a mid-sized level holds, each linked across its
//! four sides, with 196 graph points on a 14² lattice over it. Each bench is one stage `GameSpawnBuilder` runs a level
//! through: placing positions on the map, flooding the cross table, and weighing the level's game graph.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use uuid::Uuid;
use xrf_level::{LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_math::{Aabb, Vector3d};
use xrf_spawn::GraphCrossTableCell;
use xrf_spawn_builder::{SpawnAiMap, SpawnCrossTable, SpawnGraphPoint, SpawnLevelGameGraph};

/// Cells a side of the map.
const SIDE: u32 = 600;

/// Graph points a side of their lattice.
const LATTICE: u32 = 14;

/// Positions placed a measurement.
const PLACED: usize = 1_000;

/// No neighbour across an edge.
const NONE: u32 = (1 << 23) - 1;

fn map() -> SpawnAiMap {
  let side: i64 = i64::from(SIDE);
  let index = |x: i64, z: i64| {
    if (0..side).contains(&x) && (0..side).contains(&z) {
      (x * side + z) as u32
    } else {
      NONE
    }
  };
  let nodes: Vec<LevelAiNode> = (0..side * side)
    .map(|cell| {
      let (x, z): (i64, i64) = (cell / side, cell % side);

      LevelAiNode {
        links: [index(x - 1, z), index(x, z + 1), index(x + 1, z), index(x, z - 1)],
        high_cover: [0; 4],
        low_cover: [0; 4],
        plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
        packed_xz: cell as u32,
        packed_y: 0,
        light: 0,
      }
    })
    .collect();
  let header: LevelAiHeader = LevelAiHeader {
    version: LevelAiVersion::CsCop as u32,
    count: nodes.len() as u32,
    size: 1.0,
    size_y: 1.0,
    bounds: Aabb {
      min: Vector3d::new(0.0, 0.0, 0.0),
      max: Vector3d::new((SIDE - 1) as f32, 1.0, (SIDE - 1) as f32),
    },
    guid: Uuid::from_u128(0x4c45_5645_4c00_0000_0000_0000_0000_0001),
  };

  SpawnAiMap::new(
    header,
    &LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes).expect("nodes"),
  )
  .expect("a map")
}

fn points(map: &SpawnAiMap) -> Vec<SpawnGraphPoint> {
  let step: f32 = SIDE as f32 / LATTICE as f32;

  (0..LATTICE * LATTICE)
    .map(|index| {
      let position: Vector3d<f32> = Vector3d::new(
        (index / LATTICE) as f32 * step + step / 2.0,
        0.0,
        (index % LATTICE) as f32 * step + step / 2.0,
      );

      SpawnGraphPoint {
        name: format!("point_{index}"),
        position,
        node: map.find_node(&position).expect("a node under the point"),
        locations: [0; 4],
        connection_point_name: String::new(),
        connection_level_name: String::new(),
      }
    })
    .collect()
}

/// A position over the map, hashed from `index`, standing a little above its cell.
fn position(index: usize) -> Vector3d<f32> {
  let hash: u32 = (index as u32).wrapping_mul(0x9E37_79B1);

  Vector3d::new(
    (hash % (SIDE * 100)) as f32 / 100.0,
    0.3,
    ((hash >> 8) % (SIDE * 100)) as f32 / 100.0,
  )
}

fn bench_level(criterion: &mut Criterion) {
  let map: SpawnAiMap = map();
  let points: Vec<SpawnGraphPoint> = points(&map);
  let nodes: Vec<u32> = points.iter().map(|point| point.node).collect();
  let cells: Vec<GraphCrossTableCell> = SpawnCrossTable::build(&map, &nodes).expect("a cross table");
  let positions: Vec<Vector3d<f32>> = (0..PLACED).map(position).collect();

  assert_eq!(cells.len(), map.get_node_count(), "a cell a node");
  assert!(
    SpawnLevelGameGraph::build(&map, &points, &cells).is_ok(),
    "the level's graph builds"
  );

  let mut group = criterion.benchmark_group("level");

  group.throughput(Throughput::Elements(PLACED as u64));
  group.bench_function("map/place", |bencher| {
    bencher.iter(|| {
      positions
        .iter()
        .map(|position| map.place(black_box(position)))
        .fold(0_u32, u32::wrapping_add)
    });
  });
  group.sample_size(10);
  group.throughput(Throughput::Elements(map.get_node_count() as u64));
  group.bench_function("cross_table/build", |bencher| {
    bencher.iter(|| black_box(SpawnCrossTable::build(&map, black_box(&nodes)).expect("a cross table")));
  });
  group.throughput(Throughput::Elements(points.len() as u64));
  group.bench_function("graph/build", |bencher| {
    bencher.iter(|| black_box(SpawnLevelGameGraph::build(&map, black_box(&points), &cells).expect("a graph")));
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
  targets = bench_level
}
criterion_main!(benches);

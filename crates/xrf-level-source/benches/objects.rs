//! What listing a level's objects costs each time its spawn is read, over a level made here about the size of Zaton's:
//! 4096 spawned objects of 128 sections, 512 patrol paths of eight points, and 256 graph points.
//!
//! - **Describe.** The listing the viewer shows, in source order.
//! - **Helpers.** The listing as the shapes the renderer draws for it.
//!
//! Everything else the crate reads goes through a mounted file system, where the disk decides.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_collections::HashMap;
use xrf_level_source::{LevelObjectSources, LevelObjectsDescription, LevelSpawn, fixtures};
use xrf_math::Vector3d;
use xrf_renderer_contract::RenderLevelHelpers;
use xrf_spawn::{Patrol, PatrolLink, PatrolPoint, SpawnLevelGraph, SpawnLevelGraphPoint};

const OBJECTS: usize = 4096;
const SECTIONS: usize = 128;
const PATROLS: usize = 512;
const PATROL_POINTS: u32 = 8;
const GRAPH_POINTS: u16 = 256;

fn spawn() -> LevelSpawn {
  LevelSpawn {
    objects: (0..OBJECTS)
      .map(|index| fixtures::new_artefact(&format!("zat_item_{index:04}"), &format!("af_{}", index % SECTIONS)))
      .collect(),
    arrivals: Vec::new(),
    releases: HashMap::new(),
  }
}

/// A path walked point to point and back to its first.
fn patrol(index: usize) -> Patrol {
  Patrol {
    name: format!("zat_walk_{index:03}"),
    points: (0..PATROL_POINTS)
      .map(|point| PatrolPoint {
        name: format!("wp{point:02}"),
        position: Vector3d::new(index as f32, 0.0, point as f32 * 4.0),
        flags: 0,
        level_vertex_id: point,
        game_vertex_id: 0,
      })
      .collect(),
    links: (0..PATROL_POINTS)
      .map(|point| PatrolLink {
        index: point,
        links: vec![((point + 1) % PATROL_POINTS, 1.0)],
      })
      .collect(),
  }
}

fn graph() -> SpawnLevelGraph {
  SpawnLevelGraph {
    levels: Vec::new(),
    points: (0..GRAPH_POINTS)
      .map(|vertex| SpawnLevelGraphPoint {
        game_vertex_id: vertex,
        level_point: Vector3d::new(f32::from(vertex), 0.0, 0.0),
      })
      .collect(),
    patrols: (0..PATROLS).map(patrol).collect(),
  }
}

fn bench_objects(criterion: &mut Criterion) {
  let spawn: LevelSpawn = spawn();
  let graph: SpawnLevelGraph = graph();
  let sources: LevelObjectSources<'_> = LevelObjectSources {
    graph: Some(&graph),
    ..LevelObjectSources::of_spawn(&spawn)
  };
  let described: LevelObjectsDescription = LevelObjectsDescription::describe(&sources);
  let listed: usize = OBJECTS + PATROLS * (1 + PATROL_POINTS as usize) + usize::from(GRAPH_POINTS);

  assert_eq!(described.objects.len(), listed, "every object is listed");
  assert_eq!(
    RenderLevelHelpers::from(&described).objects.len(),
    listed,
    "every object has a helper"
  );

  let mut group = criterion.benchmark_group("objects");

  group.throughput(Throughput::Elements(listed as u64));
  group.bench_function("describe", |bencher| {
    bencher.iter(|| black_box(LevelObjectsDescription::describe(black_box(&sources))));
  });
  group.bench_function("helpers", |bencher| {
    bencher.iter(|| black_box(RenderLevelHelpers::from(black_box(&described))));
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
  targets = bench_objects
}
criterion_main!(benches);

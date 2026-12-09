//! What reading and writing a spawn set cost, whole and in the parts a tool reads, over a set made here.
//!
//! The set is laid out like a Call of Pripyat `all.spawn` of 30 MB:
//! - Five levels with Zaton's, Jupiter's and Pripyat's AI node counts and two small undergrounds.
//! - 3,500 game vertices, each with four edges and three level points.
//! - A cross table cell per node, which is most of the bytes.
//! - 4,000 restrictors carrying custom data, 600 patrols and 2,000 artefact points.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use uuid::Uuid;
use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_math::Vector3d;
use xrf_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectInherited, AlifeObjectSpaceRestrictor, ArtefactSpawnPoint, ClsId,
  GraphCrossTable, GraphCrossTableCell, GraphEdge, GraphHeader, GraphLevel, GraphLevelPoint, GraphVertex, Patrol,
  PatrolLink, PatrolPoint, SpawnALifeSpawnsChunk, SpawnArtefactSpawnsChunk, SpawnFile, SpawnGraphsChunk,
  SpawnHeaderChunk, SpawnPacketHeader, SpawnPatrolsChunk, U32Bytes,
};

/// AI nodes of each level, its cross table's cells.
const LEVEL_NODES: [u32; 5] = [1_700_000, 1_400_000, 1_100_000, 150_000, 150_000];

/// Game vertices a level holds.
const LEVEL_VERTICES: u16 = 700;

/// Edges and level points of each vertex.
const VERTEX_EDGES: u8 = 4;
const VERTEX_POINTS: u8 = 3;

const OBJECTS: u16 = 4_000;
const PATROLS: u32 = 600;
const PATROL_POINTS: u32 = 4;
const ARTEFACT_POINTS: u32 = 2_000;

/// The level read on its own: the largest.
const READ_LEVEL: &str = "level_0";

fn guid(salt: u128) -> Uuid {
  Uuid::from_u128(0x78e5_5023_10b1_426f_9247_bb68_0e5f_e0b7 ^ salt)
}

fn graph() -> SpawnGraphsChunk {
  let vertices_per_level: u32 = u32::from(LEVEL_VERTICES);
  let mut graph: SpawnGraphsChunk = SpawnGraphsChunk {
    header: GraphHeader {
      version: 10,
      vertices_count: 0,
      edges_count: 0,
      points_count: 0,
      guid: guid(0),
      levels_count: 0,
    },
    levels: Vec::new(),
    vertices: Vec::new(),
    edges: Vec::new(),
    points: Vec::new(),
    cross_tables: Vec::new(),
  };

  for (level, nodes) in (0u8..).zip(LEVEL_NODES) {
    let first: u32 = u32::from(level) * vertices_per_level;

    graph.levels.push(GraphLevel {
      name: format!("level_{level}"),
      offset: Vector3d::new(f32::from(level) * 1000.0, 0.0, 0.0),
      id: level,
      section: format!("level_{level}"),
      guid: guid(u128::from(level) + 1),
    });

    for vertex in 0..vertices_per_level {
      let at: f32 = vertex as f32;

      graph.vertices.push(GraphVertex {
        level_point: Vector3d::new(at, 1.0, at * 0.5),
        game_point: Vector3d::new(at + f32::from(level) * 1000.0, 1.0, at * 0.5),
        level_id: level,
        level_vertex_id: vertex * (nodes / vertices_per_level),
        vertex_type: U32Bytes(0, 0, 0, 0),
        edges_offset: 0,
        level_points_offset: 0,
        edges_count: VERTEX_EDGES,
        level_points_count: VERTEX_POINTS,
      });
      graph.edges.extend((1..=u32::from(VERTEX_EDGES)).map(|step| GraphEdge {
        game_vertex_id: (first + (vertex + step) % vertices_per_level) as u16,
        distance: step as f32 * 12.5,
      }));
      graph
        .points
        .extend((0..u32::from(VERTEX_POINTS)).map(|point| GraphLevelPoint {
          position: Vector3d::new(at, 1.0, point as f32),
          level_vertex_id: vertex * 3 + point,
          distance: point as f32,
        }));
    }

    graph.cross_tables.push(GraphCrossTable {
      version: 10,
      nodes_count: nodes,
      vertices_count: vertices_per_level,
      level_guid: guid(u128::from(level) + 1),
      game_guid: guid(0),
      cells: (0..nodes)
        .map(|node| GraphCrossTableCell {
          game_vertex_id: (first + node / (nodes / vertices_per_level + 1)) as u16,
          distance: (node % 97) as f32 * 0.7,
        })
        .collect(),
    });
  }

  graph.derive_layout().expect("a graph laid out");
  graph
}

/// One restrictor, on a game vertex of each level in turn.
fn object(index: u16) -> AlifeObject {
  let level: u16 = index % LEVEL_NODES.len() as u16;
  let at: f32 = f32::from(index);

  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("space_restrictor"),
      name: format!("{READ_LEVEL}_restrictor_{index}"),
      script_game_id: 0,
      script_rp: 0xFE,
      position: Vector3d::new(at, 2.0, at * 0.5),
      direction: Vector3d::new(0.0, 0.0, 0.0),
      respawn_time: 0,
      parent_id: SpawnPacketHeader::NO_PARENT_ID,
      phantom_id: u16::MAX,
      script_flags: SpawnPacketHeader::FLAG_SPAWN_VERSION | 1,
      version: 128,
      game_type: 1,
      script_version: 12,
      client_data: Vec::new(),
      spawn_id: index,
    },
    clsid: ClsId::SpcRsS,
    inherited: AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
      base: AlifeObjectAbstract {
        game_vertex_id: level * LEVEL_VERTICES + index % LEVEL_VERTICES,
        distance: 4.5,
        direct_control: 1,
        level_vertex_id: u32::from(index) * 7,
        flags: 0,
        custom_data: format!("[logic]\nactive = sr_idle@{index}\n\n[sr_idle@{index}]\non_actor_inside = nil\n"),
        story_id: u32::MAX,
        spawn_story_id: u32::MAX,
      },
      shape: Vec::new(),
      restrictor_type: 3,
    })),
  }
}

fn patrol(index: u32) -> Patrol {
  Patrol {
    name: format!("{READ_LEVEL}_patrol_{index}"),
    points: (0..PATROL_POINTS)
      .map(|point| PatrolPoint {
        name: format!("wp{point:02}"),
        position: Vector3d::new(index as f32, 0.0, point as f32),
        flags: 0,
        level_vertex_id: index * PATROL_POINTS + point,
        game_vertex_id: (index % u32::from(LEVEL_VERTICES)) as u16,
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

fn spawn() -> SpawnFile {
  let graphs: SpawnGraphsChunk = graph();

  SpawnFile {
    header: SpawnHeaderChunk {
      version: 10,
      guid: guid(0xFF),
      graph_guid: graphs.header.guid,
      objects_count: u32::from(OBJECTS),
      levels_count: u32::from(graphs.header.levels_count),
    },
    alife_spawn: SpawnALifeSpawnsChunk {
      objects: (0..OBJECTS).map(object).collect(),
    },
    artefact_spawn: SpawnArtefactSpawnsChunk {
      nodes: (0..ARTEFACT_POINTS)
        .map(|point| ArtefactSpawnPoint {
          position: Vector3d::new(point as f32, 0.0, 0.0),
          level_vertex_id: point,
          distance: 1.0,
        })
        .collect(),
    },
    patrols: SpawnPatrolsChunk {
      patrols: (0..PATROLS).map(patrol).collect(),
    },
    graphs,
  }
}

fn written(spawn: &SpawnFile) -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  spawn.write_to(&mut bytes).expect("a written spawn set");
  bytes
}

/// The set's root chunks, walked as a tool reading one part walks them.
fn chunks(bytes: Vec<u8>) -> Vec<ChunkReader<InMemoryChunkDataSource>> {
  ChunkReader::from_vec(bytes)
    .and_then(|mut reader| reader.read_children())
    .expect("a spawn set's chunks")
}

fn bench_spawn(criterion: &mut Criterion) {
  let spawn: SpawnFile = spawn();
  let bytes: Vec<u8> = written(&spawn);
  let read: SpawnFile = SpawnFile::read_from_chunk(&mut ChunkReader::from_vec(bytes.clone()).expect("a reader"))
    .expect("a readable spawn set");

  assert_eq!(written(&read), bytes, "the set to come back byte for byte");

  let mut group = criterion.benchmark_group("spawn");

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  // The bytes are cloned outside the measurement, since a read takes them by value as a tool's open does.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        let read: SpawnFile = SpawnFile::read_from_chunk(&mut ChunkReader::from_vec(bytes).expect("a reader"))
          .expect("a readable spawn set");

        black_box(read.alife_spawn.objects.len())
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(written(black_box(&spawn)).len()));
  });
  group.bench_function("read_graphs", |bencher| {
    bencher.iter_batched(
      || chunks(bytes.clone()),
      |chunks| {
        black_box(
          SpawnFile::read_graphs_from_chunks(&chunks)
            .expect("a game graph")
            .vertices
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("read_objects", |bencher| {
    bencher.iter_batched(
      || chunks(bytes.clone()),
      |chunks| {
        let placed = SpawnFile::read_objects_from_chunks(&chunks).expect("placed objects");

        assert_eq!(placed.objects.len(), usize::from(OBJECTS), "every object placed");
        black_box(placed.objects.len())
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("read_level_objects", |bencher| {
    bencher.iter_batched(
      || chunks(bytes.clone()),
      |chunks| {
        let level = SpawnFile::read_level_objects_from_chunks(&chunks, READ_LEVEL).expect("a level's objects");

        assert!(!level.objects.is_empty(), "the level places objects");
        black_box(level.objects.len())
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("read_level_graph", |bencher| {
    bencher.iter_batched(
      || chunks(bytes.clone()),
      |chunks| {
        let graph = SpawnFile::read_level_graph_from_chunks(&chunks, READ_LEVEL).expect("a level's graph");

        assert!(!graph.points.is_empty(), "the level holds vertices");
        black_box(graph.points.len())
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("assert_engine_layout", |bencher| {
    bencher.iter(|| {
      black_box(&spawn.graphs)
        .assert_engine_layout()
        .expect("an engine layout");
    });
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
  targets = bench_spawn
}
criterion_main!(benches);

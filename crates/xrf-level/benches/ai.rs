//! What reading, writing, packing and verifying a level's AI map cost, over a map made here.
//!
//! The map is a square grid of nodes, each linked both ways to its four neighbours, as large as Zaton's 1.7 million
//! nodes. Every node carries a hashed plane, cover and height, so no decoded field is constant.

use std::hint::black_box;

use uuid::Uuid;
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};
use xrf_chunk::ChunkWriter;
use xrf_level::{LevelAiFile, LevelAiGraphVerifier, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_math::{Aabb, Vector3d};
use xrf_testing::SyntheticNoise;

/// Nodes a side of the grid: 1,300² is 1.69 million nodes, Zaton's count.
const SIDE: u32 = 1300;

/// The side of one cell, as every shipped map uses.
const CELL: f32 = 0.7;

/// The version every shipped map of the workspace trees is written in.
const VERSION: LevelAiVersion = LevelAiVersion::CsCop;

/// The node at column `x` and row `z` of the grid, linked to each neighbour it has.
fn node(x: u32, z: u32) -> LevelAiNode {
  let none: u32 = (1 << VERSION.get_link_bits()) - 1;
  let index: u32 = x * SIDE + z;
  let noise: u32 = SyntheticNoise::hash(index, index >> 7);
  let cover = |shift: u32| [0, 4, 8, 12].map(|part| ((noise >> (shift + part)) & 0xF) as u8);

  LevelAiNode {
    links: [
      if x > 0 { index - SIDE } else { none },
      if z + 1 < SIDE { index + 1 } else { none },
      if x + 1 < SIDE { index + SIDE } else { none },
      if z > 0 { index - 1 } else { none },
    ],
    high_cover: cover(0),
    low_cover: cover(16),
    plane: noise as u16,
    packed_xz: index,
    packed_y: (noise >> 16) as u16,
    light: 0,
  }
}

fn nodes() -> Vec<LevelAiNode> {
  (0..SIDE).flat_map(|x| (0..SIDE).map(move |z| node(x, z))).collect()
}

fn header() -> LevelAiHeader {
  let extent: f32 = (SIDE - 1) as f32 * CELL;

  LevelAiHeader {
    version: VERSION as u32,
    count: SIDE * SIDE,
    size: CELL,
    size_y: 40.0,
    bounds: Aabb {
      min: Vector3d::new(0.0, -10.0, 0.0),
      max: Vector3d::new(extent, 30.0, extent),
    },
    guid: Uuid::from_u128(0x5EED),
  }
}

/// The map framed as the file the engine reads.
fn map_bytes(header: &LevelAiHeader, nodes: &LevelAiNodes) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelAiFile { header: header.clone() }
    .write(nodes, &mut writer)
    .expect("a written map");

  writer.buffer
}

fn bench_ai(criterion: &mut Criterion) {
  let decoded: Vec<LevelAiNode> = nodes();
  let header: LevelAiHeader = header();
  let packed: LevelAiNodes = LevelAiNodes::from_nodes(VERSION, &decoded).expect("a grid packs");
  let bytes: Vec<u8> = map_bytes(&header, &packed);

  assert_eq!(
    packed.get_node(12_345),
    Some(decoded[12_345]),
    "a node to come back as packed"
  );

  let mut group = criterion.benchmark_group("ai");

  group.throughput(Throughput::Elements(u64::from(header.count)));
  // The bytes are cloned outside the measurement, since the read takes them by value as a level open does.
  group.bench_function("read", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| {
        let (_, nodes): (LevelAiFile, LevelAiNodes) =
          LevelAiFile::read_with_nodes_from_bytes(black_box(bytes)).expect("a readable map");

        black_box(nodes.get_count())
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| black_box(map_bytes(black_box(&header), black_box(&packed))));
  });
  group.bench_function("pack", |bencher| {
    bencher.iter(|| black_box(LevelAiNodes::from_nodes(VERSION, black_box(&decoded)).expect("a grid packs")));
  });
  group.bench_function("decode", |bencher| {
    bencher.iter(|| {
      black_box(&packed).iter_nodes().fold(0u64, |total, node| {
        total + u64::from(node.packed_y) + u64::from(node.plane)
      })
    });
  });
  group.bench_function("position", |bencher| {
    bencher.iter(|| {
      black_box(&packed)
        .iter_nodes()
        .map(|node| header.get_node_position(&node).y)
        .sum::<f32>()
    });
  });
  group.bench_function("verify", |bencher| {
    bencher.iter(|| {
      let result = LevelAiGraphVerifier::verify(black_box(&header), black_box(&packed), "level.ai");
      let components: u32 = result.stats.expect("a verified map").components;

      assert_eq!(components, 1, "the grid to be one part");
      black_box(components)
    });
  });
  group.finish();
}

bench_main!(bench_ai);

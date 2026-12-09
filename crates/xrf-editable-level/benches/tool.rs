//! What reading and writing the Level Editor's binary tools costs, over tools made here.
//!
//! - **AI map.** A 1,300² grid of nodes, 1.69 million, Zaton's count, each linked to its four neighbours.
//! - **Detail objects.** An 817² slot grid, 667,489 slots, the largest shipped, planting a dozen objects.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkLayout;
use xrf_editable_level::{
  EditableAiMapNode, EditableAiMapParams, EditableAiMapTool, EditableDetailHeader, EditableDetailObject,
  EditableDetailObjectTool,
};
use xrf_math::{Aabb, AiNodePosition, Vector3d};

/// Nodes a side of the AI map.
const AI_SIDE: u32 = 1300;

/// Slots a side of the detail grid.
const DETAIL_SIDE: u32 = 817;

/// The node at column `x` and row `z`, linked to each neighbour it has; a link of all ones is none.
fn ai_node(x: u32, z: u32) -> EditableAiMapNode {
  let none: u32 = (1 << 24) - 1;
  let index: u32 = x * AI_SIDE + z;
  let noise: u32 = index.wrapping_mul(0x9E37_79B1) ^ (index >> 7).wrapping_mul(0x85EB_CA77);
  let half: i32 = (AI_SIDE / 2).cast_signed();

  EditableAiMapNode {
    links: [
      if x > 0 { index - AI_SIDE } else { none },
      if z + 1 < AI_SIDE { index + 1 } else { none },
      if x + 1 < AI_SIDE { index + AI_SIDE } else { none },
      if z > 0 { index - 1 } else { none },
    ],
    plane: noise as u16,
    position: AiNodePosition {
      x: i16::try_from(x.cast_signed() - half).expect("a column within i16"),
      y: (noise >> 16) as u16,
      z: i16::try_from(z.cast_signed() - half).expect("a row within i16"),
    },
    flags: (noise >> 8) as u8 & 0x0F,
  }
}

fn ai_map() -> EditableAiMapTool {
  let extent: f32 = AI_SIDE as f32 * 0.35;

  EditableAiMapTool::new(
    Aabb {
      min: Vector3d::new(-extent, -10.0, -extent),
      max: Vector3d::new(extent, 30.0, extent),
    },
    EditableAiMapParams::default(),
    (0..AI_SIDE)
      .flat_map(|x| (0..AI_SIDE).map(move |z| ai_node(x, z)))
      .collect(),
  )
}

/// The slot at `cell`: hashed words, as the editor's grid stores its slots.
fn detail_slot(cell: u32) -> [u32; EditableDetailObjectTool::SLOT_WORDS] {
  let hash = |salt: u32| (cell ^ salt).wrapping_mul(0x9E37_79B1) ^ cell.wrapping_mul(0x85EB_CA77);

  [hash(1), hash(2), hash(3), hash(4)]
}

fn details() -> EditableDetailObjectTool {
  let extent: f32 = DETAIL_SIDE as f32;

  EditableDetailObjectTool {
    flags: 0,
    header: EditableDetailHeader {
      version: 3,
      object_count: 12,
      offset_x: (DETAIL_SIDE / 2).cast_signed(),
      offset_z: (DETAIL_SIDE / 2).cast_signed(),
      size_x: DETAIL_SIDE,
      size_z: DETAIL_SIDE,
    },
    objects: (0..12)
      .map(|index| EditableDetailObject::new(format!("details\\grass_{index}"), 0.5, 1.5, 0))
      .collect(),
    color_indices: Vec::new(),
    slots: (0..DETAIL_SIDE * DETAIL_SIDE).map(detail_slot).collect(),
    bbox: Aabb {
      min: Vector3d::new(-extent, -20.0, -extent),
      max: Vector3d::new(extent, 40.0, extent),
    },
    base_texture: Some(String::from("detail\\detail_base")),
    density: 0.2,
    snap_objects: Vec::new(),
    layout: ChunkLayout::default(),
  }
}

fn bench_tool(criterion: &mut Criterion) {
  let ai_map: EditableAiMapTool = ai_map();
  let ai_bytes: Vec<u8> = ai_map.write_to_bytes().expect("a written AI map");

  assert_eq!(
    EditableAiMapTool::read_from_bytes(ai_bytes.clone())
      .expect("a readable AI map")
      .nodes,
    ai_map.nodes,
    "every node to come back"
  );

  let details: EditableDetailObjectTool = details();
  let detail_bytes: Vec<u8> = details.write_to_bytes().expect("a written detail tool");

  assert_eq!(
    EditableDetailObjectTool::read_from_bytes(detail_bytes.clone())
      .expect("a readable detail tool")
      .slots,
    details.slots,
    "every slot to come back"
  );

  let mut group = criterion.benchmark_group("tool");

  group.throughput(Throughput::Elements(ai_map.nodes.len() as u64));
  // The bytes are cloned outside the measurement, since a read takes them by value as a scene open does.
  group.bench_function("ai_map/read", |bencher| {
    bencher.iter_batched(
      || ai_bytes.clone(),
      |bytes| {
        black_box(
          EditableAiMapTool::read_from_bytes(bytes)
            .expect("a readable AI map")
            .nodes
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("ai_map/write", |bencher| {
    bencher.iter(|| black_box(black_box(&ai_map).write_to_bytes().expect("a written AI map").len()));
  });
  group.throughput(Throughput::Elements(details.slots.len() as u64));
  group.bench_function("details/read", |bencher| {
    bencher.iter_batched(
      || detail_bytes.clone(),
      |bytes| {
        black_box(
          EditableDetailObjectTool::read_from_bytes(bytes)
            .expect("a readable detail tool")
            .slots
            .len(),
        )
      },
      BatchSize::LargeInput,
    );
  });
  group.bench_function("details/write", |bencher| {
    bencher.iter(|| {
      black_box(
        black_box(&details)
          .write_to_bytes()
          .expect("a written detail tool")
          .len(),
      )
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
  targets = bench_tool
}
criterion_main!(benches);

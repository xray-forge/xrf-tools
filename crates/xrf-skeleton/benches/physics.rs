//! What a bone's physics costs to read and write, once per bone of a skinned OGF's IK data or an editable object.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_skeleton::{SkeletonBoneShape, SkeletonBoneShapeKind, SkeletonJointLimit};

/// Bones of the bench skeleton, a stalker's.
const BONES: usize = 45;

/// `BONES` bone shapes, each a box with every float distinct, as an IK data chunk lists them.
fn shapes() -> Vec<u8> {
  let mut bytes: Vec<u8> = Vec::new();

  for bone in 0..BONES {
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());

    let floats: u64 = (SkeletonBoneShape::SERIALIZED_SIZE - 4) / 4;

    (0..floats).for_each(|index| bytes.extend_from_slice(&((bone as f32) + index as f32 * 0.01).to_le_bytes()));
  }

  bytes
}

/// Reads `BONES` records of one kind back to back.
fn read_all<T: ChunkReadWrite>(bytes: &[u8]) -> Vec<T> {
  let mut reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(bytes).expect("opens");

  (0..BONES).map(|_| reader.read_xr().expect("reads")).collect()
}

fn bench_physics(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("physics");
  let shape_bytes: Vec<u8> = shapes();
  let limit_bytes: Vec<u8> = (0..BONES * 4)
    .flat_map(|index| (index as f32 * 0.1).to_le_bytes())
    .collect();
  let shapes: Vec<SkeletonBoneShape> = read_all(&shape_bytes);
  let limits: Vec<SkeletonJointLimit> = read_all(&limit_bytes);

  assert_eq!(shapes[BONES - 1].kind, SkeletonBoneShapeKind::Box);
  assert_eq!(limits.len(), BONES);

  group.throughput(Throughput::Elements(BONES as u64));
  group.bench_function("bone_shape/read", |bencher| {
    bencher.iter(|| black_box(read_all::<SkeletonBoneShape>(black_box(&shape_bytes))));
  });
  group.bench_function("bone_shape/write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&shapes)
        .iter()
        .for_each(|shape| shape.write(&mut writer).expect("writes"));
      black_box(writer.into_bytes())
    });
  });
  group.bench_function("joint_limit/read", |bencher| {
    bencher.iter(|| black_box(read_all::<SkeletonJointLimit>(black_box(&limit_bytes))));
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_physics
}
criterion_main!(benches);

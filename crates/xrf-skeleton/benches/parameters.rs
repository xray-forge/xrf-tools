//! What a bank's motion parameters cost to read and write, once per `.omf` or skinned OGF loaded or saved.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_skeleton::{SkeletonMotionDefinition, SkeletonMotionMark, SkeletonMotionParametersChunk, SkeletonPart};

/// Bones of the bench skeleton, a stalker's.
const BONES: u32 = 45;

/// Motions the bench bank defines, between a weapon's few and `stalker_animation.omf`'s 979.
const MOTIONS: usize = 200;

/// The four partitions a human bank declares, each bone keyed by a run interleaved across them.
fn parts() -> Vec<SkeletonPart> {
  ["default", "legs", "torso", "head"]
    .iter()
    .enumerate()
    .map(|(part, name)| SkeletonPart {
      name: String::from(*name),
      bones: (0..BONES)
        .filter(|bone| *bone as usize % 4 == part)
        .map(|bone| (format!("bip01_bone_{bone:02}"), bone))
        .collect(),
    })
    .collect()
}

/// A definition, every fourth carrying two foot contacts as a walk's do.
fn definition(index: usize) -> SkeletonMotionDefinition {
  let mark = |name: &str| SkeletonMotionMark {
    name: String::from(name),
    terminator: String::from("\r\n"),
    intervals: vec![(0.1, 0.3), (0.6, 0.8)],
  };

  SkeletonMotionDefinition {
    name: format!("norm_torso_{index:03}_walk_fwd"),
    flags: 0b101_0010,
    bone_or_part: (index % 4) as u16,
    motion: index as u16,
    speed: 1.0,
    power: 1.0,
    accrue: 2.0,
    falloff: 2.0,
    marks: match index % 4 {
      0 => vec![mark("Left"), mark("Right")],
      _ => Vec::new(),
    },
  }
}

fn bench_parameters_chunk(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("parameters_chunk");
  let chunk: SkeletonMotionParametersChunk = SkeletonMotionParametersChunk {
    version: SkeletonMotionParametersChunk::MAXIMUM_VERSION,
    parts: parts(),
    motions: (0..MOTIONS).map(definition).collect(),
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  chunk.write(&mut writer).expect("writes");

  let bytes: Vec<u8> = writer.into_bytes();
  let read = || {
    SkeletonMotionParametersChunk::read(&mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(&bytes).expect("opens"))
      .expect("reads")
  };

  assert_eq!(read().motions, chunk.motions);
  assert_eq!(read().get_bones_count(), BONES as usize);

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| black_box(read()));
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&chunk).write(&mut writer).expect("writes");
      black_box(writer.into_bytes())
    });
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_parameters_chunk
}
criterion_main!(benches);

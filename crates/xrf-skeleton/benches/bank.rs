//! What a motion bank costs to read and write, once per `.omf` or skinned OGF loaded or saved.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_skeleton::{
  SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionMark, SkeletonMotionPayload,
  SkeletonPart, SkeletonPartBone,
};

/// Bones of the bench skeleton, a stalker's.
const BONES: u32 = 45;

/// Motions of the bench bank, between a weapon's few and `stalker_animation.omf`'s 979.
const MOTIONS: usize = 200;

/// Key bytes a payload holds, the motions bench's 45 bones over 80 frames. A bank stores them as they are, so what they
/// say costs nothing here.
const KEYS: usize = 19_669;

/// The four partitions a human bank declares, each bone keyed by a run interleaved across them.
fn parts() -> Vec<SkeletonPart> {
  ["default", "legs", "torso", "head"]
    .iter()
    .enumerate()
    .map(|(part, name)| SkeletonPart {
      name: String::from(*name),
      bones: (0..BONES)
        .filter(|bone| *bone as usize % 4 == part)
        .map(|bone| SkeletonPartBone {
          name: format!("bip01_bone_{bone:02}"),
          run: bone,
        })
        .collect(),
    })
    .collect()
}

/// A motion, every fourth carrying two foot contacts as a walk's do.
fn motion(index: usize) -> SkeletonMotion {
  let mark = |name: &str| SkeletonMotionMark {
    name: String::from(name),
    terminator: String::from("\r\n"),
    intervals: vec![(0.1, 0.3), (0.6, 0.8)],
  };
  let name: String = format!("norm_torso_{index:03}_walk_fwd");

  SkeletonMotion {
    definition: SkeletonMotionDefinition {
      name: name.clone(),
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
    },
    payload: SkeletonMotionPayload {
      label: name,
      count: 80,
      keys: (0..KEYS).map(|byte| (byte * 31 + index) as u8).collect(),
    },
  }
}

fn bench_bank(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("bank");
  let bank: SkeletonMotionBank = SkeletonMotionBank {
    version: SkeletonMotionBank::MAXIMUM_VERSION,
    parts: parts(),
    motions: (0..MOTIONS).map(motion).collect(),
  };
  let mut bytes: Vec<u8> = Vec::new();

  bank.write_to(&mut bytes).expect("writes");

  let read = || {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)
      .and_then(|mut reader| reader.read_children())
      .expect("opens");

    SkeletonMotionBank::read_from_chunks(&chunks).expect("reads")
  };

  assert_eq!(read(), bank);
  assert_eq!(bank.get_bones_count(), BONES as usize);

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read_from_chunks", |bencher| {
    bencher.iter(|| black_box(read()));
  });
  group.bench_function("write_to", |bencher| {
    bencher.iter(|| {
      let mut bytes: Vec<u8> = Vec::new();

      black_box(&bank).write_to(&mut bytes).expect("writes");
      black_box(bytes)
    });
  });

  group.finish();
}

criterion_group! {
  name = benches;
  config = Criterion::default().sample_size(20);
  targets = bench_bank
}
criterion_main!(benches);

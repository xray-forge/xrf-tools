//! What a motion bank costs to read and write, once per `.omf` or skinned OGF loaded or saved.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_skeleton::fixtures::SkeletonMotionFixture;
use xrf_skeleton::{SkeletonMotionBank, SkeletonMotionMark, SkeletonPart, SkeletonPartBone};

/// What the bank holds [`MOTIONS`] of, between a weapon's few and `stalker_animation.omf`'s 979.
const MOTION: SkeletonMotionFixture = SkeletonMotionFixture::STALKER;
const MOTIONS: usize = 200;

/// The four partitions a human bank declares, each bone keyed by a run interleaved across them.
fn parts() -> Vec<SkeletonPart> {
  ["default", "legs", "torso", "head"]
    .iter()
    .enumerate()
    .map(|(part, name)| SkeletonPart {
      name: String::from(*name),
      bones: (0..MOTION.bones)
        .filter(|bone| bone % 4 == part)
        .map(|bone| SkeletonPartBone {
          name: SkeletonMotionFixture::render_bone_name(bone),
          run: bone as u32,
        })
        .collect(),
    })
    .collect()
}

/// The bank, every fourth motion carrying two foot contacts as a walk's do.
fn bank() -> SkeletonMotionBank {
  let mark = |name: &str| SkeletonMotionMark {
    name: String::from(name),
    terminator: String::from("\r\n"),
    intervals: vec![(0.1, 0.3), (0.6, 0.8)],
  };
  let mut bank: SkeletonMotionBank =
    MOTION.render_bank((0..MOTIONS).map(|index| format!("norm_torso_{index:03}_walk_fwd")));

  bank.parts = parts();

  for motion in bank.motions.iter_mut().step_by(4) {
    motion.definition.marks = vec![mark("Left"), mark("Right")];
  }

  bank
}

fn bench_bank(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("bank");
  let bank: SkeletonMotionBank = bank();
  let mut bytes: Vec<u8> = Vec::new();

  bank.write_to(&mut bytes).expect("writes");

  let read = || {
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_bytes(&bytes)
      .and_then(|mut reader| reader.read_children())
      .expect("opens");

    SkeletonMotionBank::read_from_chunks(&chunks).expect("reads")
  };

  assert_eq!(read(), bank);
  assert_eq!(bank.get_bones_count(), MOTION.bones);

  group.sample_size(20);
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

bench_main!(bench_bank);

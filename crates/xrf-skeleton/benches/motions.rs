//! What a motion costs to decode, once per motion a viewer plays, a visual bakes or an object decompiles, and what a
//! bank of them costs to read and write, once per `.omf` or skinned OGF loaded or saved.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter, InMemoryChunkDataSource};
use xrf_skeleton::{SkeletonBoneMotion, SkeletonMotion, SkeletonMotionsChunk};

/// Bones of the bench skeleton, a stalker's.
const BONES: usize = 45;

/// Frames of the bench motion, about the shipped banks' mean (77).
const FRAMES: u32 = 80;

/// Motions of the bench bank, between a weapon's few and `stalker_animation.omf`'s 979.
const MOTIONS: usize = 200;

/// A run's flags, as `SkeletonMotions.hpp` names them.
const TRANSLATION_KEYS_PRESENT: u8 = 1 << 0;
const ROTATION_KEYS_ABSENT: u8 = 1 << 1;
const TRANSLATION_KEYS_16_BIT: u8 = 1 << 2;

/// The flags of bone `bone`'s run, mixed as the shipped banks mix them: of 20 runs, nine stream rotations over a held
/// offset, nine hold both, one streams 8 bit translations and one 16 bit ones.
fn flags(bone: usize) -> u8 {
  match bone % 20 {
    0..9 => 0,
    9..18 => ROTATION_KEYS_ABSENT,
    18 => TRANSLATION_KEYS_PRESENT,
    _ => TRANSLATION_KEYS_PRESENT | TRANSLATION_KEYS_16_BIT,
  }
}

/// A motion of `BONES` runs over `FRAMES` frames, its keys wandering as a recorded one's do.
fn motion(index: usize) -> SkeletonMotion {
  let mut keys: Vec<u8> = Vec::new();

  for bone in 0..BONES {
    let flags: u8 = flags(bone);
    let wander =
      |frame: u32, component: usize| ((frame as f32 * 0.21 + (bone + component) as f32).sin() * 30000.0) as i16;

    keys.push(flags);

    if flags & ROTATION_KEYS_ABSENT != 0 {
      (0..4).for_each(|component| keys.extend_from_slice(&wander(0, component).to_le_bytes()));
    } else {
      keys.extend_from_slice(&0xDEAD_BEEF_u32.to_le_bytes());

      for frame in 0..FRAMES {
        (0..4).for_each(|component| keys.extend_from_slice(&wander(frame, component).to_le_bytes()));
      }
    }

    if flags & TRANSLATION_KEYS_PRESENT != 0 {
      keys.extend_from_slice(&0xFEED_FACE_u32.to_le_bytes());

      for frame in 0..FRAMES {
        for component in 0..3 {
          match flags & TRANSLATION_KEYS_16_BIT != 0 {
            true => keys.extend_from_slice(&wander(frame, component).to_le_bytes()),
            false => keys.push((wander(frame, component) >> 8) as u8),
          }
        }
      }

      // The scale the keys multiply, then the offset they start from.
      [0.001_f32, 0.002, 0.001]
        .iter()
        .for_each(|value| keys.extend_from_slice(&value.to_le_bytes()));
    }

    [0.0_f32, 0.1 * bone as f32, 0.0]
      .iter()
      .for_each(|value| keys.extend_from_slice(&value.to_le_bytes()));
  }

  SkeletonMotion {
    label: format!("motion_{index:03}"),
    count: FRAMES,
    keys,
  }
}

fn bench_motion(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("motion");
  let motion: SkeletonMotion = motion(0);
  let bones: Vec<SkeletonBoneMotion> = motion.decode_bone_motions(BONES).expect("decodes");

  assert_eq!(bones.len(), BONES);
  assert_eq!(bones[0].rotations.len(), FRAMES as usize);
  assert_eq!(bones[19].translations.len(), FRAMES as usize);

  group.throughput(Throughput::Bytes(motion.keys.len() as u64));
  group.bench_function("decode_bone_motions", |bencher| {
    bencher.iter(|| black_box(black_box(&motion).decode_bone_motions(BONES).expect("decodes")));
  });

  group.finish();
}

fn bench_motions_chunk(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("motions_chunk");
  let chunk: SkeletonMotionsChunk = SkeletonMotionsChunk {
    motions: (0..MOTIONS).map(motion).collect(),
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  chunk.write(&mut writer).expect("writes");

  let bytes: Vec<u8> = writer.into_bytes();
  let read = || {
    SkeletonMotionsChunk::read(&mut ChunkReader::<InMemoryChunkDataSource>::from_bytes(&bytes).expect("opens"))
      .expect("reads")
  };

  assert_eq!(read().motions, chunk.motions);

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
  targets = bench_motion, bench_motions_chunk
}
criterion_main!(benches);

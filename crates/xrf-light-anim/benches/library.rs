//! What the colour animation library costs to read and write, once per level build or tool run that loads it, and an
//! animation to look up and play, once per lamp and once per frame a lamp's colour is asked for.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::ChunkWriter;
use xrf_light_anim::{LightAnimFile, LightAnimItem, LightAnimKey};

/// Animations the shipped library holds.
const ITEMS: usize = 154;

/// An animation of `frames` frames keyed `keys` times, evenly: the shipped median is 4 keys over 60 frames, the longest
/// 62 keys over 500.
fn item(index: usize, keys: i32, frames: u32) -> LightAnimItem {
  let step: i32 = i32::try_from(frames).expect("frames fit") / keys.max(1);

  LightAnimItem {
    name: format!("lights\\flicker_{index:03}"),
    fps: 15.0,
    frame_count: frames,
    keys: (0..keys)
      .map(|key| LightAnimKey {
        frame: key * step,
        color: 0xFF00_0000 | (0x0010_2030_u32.wrapping_mul(key.unsigned_abs() + 1) & 0x00FF_FFFF),
      })
      .collect(),
  }
}

/// A library shaped as the shipped one: 154 animations of 4 keys over 60 frames.
fn library() -> LightAnimFile {
  LightAnimFile {
    version: LightAnimFile::VERSION,
    items: (0..ITEMS).map(|index| item(index, 4, 60)).collect(),
  }
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");
  let library: LightAnimFile = library();
  let mut writer: ChunkWriter = ChunkWriter::new();

  library.write(&mut writer).expect("writes");

  let bytes: Vec<u8> = writer.buffer;

  assert_eq!(LightAnimFile::read_from_bytes(bytes.clone()).expect("reads"), library);

  group.throughput(Throughput::Bytes(bytes.len() as u64));
  group.bench_function("read_from_bytes", |bencher| {
    bencher.iter_batched(
      || bytes.clone(),
      |bytes| black_box(LightAnimFile::read_from_bytes(bytes).expect("reads")),
      BatchSize::SmallInput,
    );
  });
  group.bench_function("write", |bencher| {
    bencher.iter(|| {
      let mut writer: ChunkWriter = ChunkWriter::new();

      black_box(&library).write(&mut writer).expect("writes");
      black_box(writer.buffer)
    });
  });
  group.bench_function("find_item/last", |bencher| {
    let name: &str = "lights\\flicker_153";

    assert!(library.find_item(name).is_some());

    bencher.iter(|| black_box(black_box(&library).find_item(black_box(name))));
  });

  group.finish();
}

fn bench_playing(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("playing");

  group.throughput(Throughput::Elements(1));

  for (keys, frames) in [(4, 60), (62, 500)] {
    let item: LightAnimItem = item(0, keys, frames);
    // Between two keys, three quarters of the way through.
    let frame: i32 = i32::try_from(frames * 3 / 4).expect("frames fit") + 1;
    let seconds: f32 = 61.3;

    assert!(item.interpolate_rgb(frame).is_some());
    assert!(item.calculate_rgb(seconds).is_some());

    group.bench_function(format!("interpolate_rgb/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&item).interpolate_rgb(black_box(frame))));
    });
    group.bench_function(format!("calculate_rgb/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&item).calculate_rgb(black_box(seconds))));
    });
    group.bench_function(format!("to_loaded_keys/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&item).to_loaded_keys(black_box(false))));
    });
  }

  group.finish();
}

criterion_group!(benches, bench_file, bench_playing);
criterion_main!(benches);

//! What an object motion costs to read and write, once per `.anm` a level or a camera effect loads, and to play, once a
//! frame per animated object.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationPlayback};
use xrf_anm::AnmFile;

/// A motion whose six channels each carry `keys` keys, one a frame at 30 frames a second, values wandering as a
/// recorded camera's do. 8 keys a channel is about the corpus median file (1.3 KB), 128 about its 90th percentile.
fn motion(keys: usize) -> AnmFile {
  let channel = |offset: f32| AnimationEnvelope {
    keys: (0..keys)
      .map(|index| AnimationKey {
        value: offset + (index as f32 * 0.37).sin(),
        time: index as f32 / AnmFile::DEFAULT_FPS,
        ..AnimationKey::default()
      })
      .collect(),
    ..AnimationEnvelope::default()
  };

  let written: AnmFile = AnmFile {
    name: String::from("camera"),
    frame_start: 0,
    frame_end: i32::try_from(keys).expect("a frame range") - 1,
    fps: AnmFile::DEFAULT_FPS,
    version: AnmFile::CURRENT_VERSION,
    channels: [0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(channel),
  };

  // The format quantises each key's curve parameters, so the motion a file holds is the one read back.
  AnmFile::read_from_bytes(written.write_to_bytes().expect("writes")).expect("reads")
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");

  for keys in [8, 128] {
    let file: AnmFile = motion(keys);
    let bytes: Vec<u8> = file.write_to_bytes().expect("writes");

    assert_eq!(AnmFile::read_from_bytes(bytes.clone()).expect("reads"), file);

    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function(format!("read_from_bytes/{keys}_keys"), |bencher| {
      bencher.iter_batched(
        || bytes.clone(),
        |bytes| black_box(AnmFile::read_from_bytes(bytes).expect("reads")),
        BatchSize::SmallInput,
      );
    });
    group.bench_function(format!("write_to_bytes/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&file).write_to_bytes().expect("writes")));
    });
  }

  group.finish();
}

fn bench_playing(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("playing");

  group.throughput(Throughput::Elements(1));

  for keys in [8, 128] {
    let file: AnmFile = motion(keys);
    // Between two keys past the middle, where a key search does the most work it does in a frame.
    let time: f32 = (keys as f32 * 0.6 + 0.5) / AnmFile::DEFAULT_FPS;

    assert_ne!(file.evaluate(time), file.evaluate(0.0));

    group.bench_function(format!("evaluate/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&file).evaluate(black_box(time))));
    });
    group.bench_function(format!("evaluate_position/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&file).evaluate_position(black_box(time))));
    });
  }

  let file: AnmFile = motion(128);
  // A torrid zone looping for an hour of play.
  let elapsed: Duration = Duration::from_secs(3600) + Duration::from_millis(123);

  assert!(file.get_played_time(elapsed, AnimationPlayback::Looped) < file.get_duration_seconds());

  group.bench_function("get_played_time/looped", |bencher| {
    bencher.iter(|| black_box(black_box(&file).get_played_time(black_box(elapsed), AnimationPlayback::Looped)));
  });

  group.finish();
}

criterion_group!(benches, bench_file, bench_playing);
criterion_main!(benches);

//! What a post-process effect costs to read and write, once per `.ppe` a describer or verifier opens, and to evaluate,
//! once per time the verifier samples its noise at.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_animation_envelope::AnimationPlayback;
use xrf_chunk::ChunkWriter;
use xrf_ppe::{PpeColorChannel, PpeFile, PpeParameter};

/// An effect keyed `keys` times on its colours, blur, duality and noise, a key every half second, as a psi or
/// explosion effect is. 2 keys (540 bytes) sit between the median (361 bytes) and 90th percentile (1 KB) of the
/// corpus's 41 effects, 9 keys (2.1 KB) about its largest (2.2 KB).
fn effect(keys: usize) -> PpeFile {
  let mut effect: PpeFile = PpeFile::default();

  for index in 0..keys {
    let time: f32 = index as f32 * 0.5;
    let value: f32 = (index as f32 * 0.7).sin() * 0.5;

    for channel in PpeColorChannel::ALL {
      effect.insert_key(PpeParameter::BaseColor, channel, time, value);
      effect.insert_key(PpeParameter::AddColor, channel, time, value * 0.2);
    }

    for parameter in [
      PpeParameter::Blur,
      PpeParameter::DualityHorizontal,
      PpeParameter::NoiseIntensity,
    ] {
      effect.insert_key(parameter, PpeColorChannel::Red, time, value.abs());
    }

    effect.insert_key(
      PpeParameter::NoiseGranularity,
      PpeColorChannel::Red,
      time,
      0.3 + value.abs(),
    );
  }

  // The format quantises each key's curve parameters, so the effect a file holds is the one read back.
  PpeFile::read_from_bytes(bytes(&effect)).expect("reads")
}

fn bytes(effect: &PpeFile) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  effect.write(&mut writer).expect("writes");

  writer.buffer
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");

  for keys in [2, 9] {
    let effect: PpeFile = effect(keys);
    let bytes: Vec<u8> = bytes(&effect);

    assert_eq!(PpeFile::read_from_bytes(bytes.clone()).expect("reads"), effect);

    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function(format!("read_from_bytes/{keys}_keys"), |bencher| {
      bencher.iter_batched(
        || bytes.clone(),
        |bytes| black_box(PpeFile::read_from_bytes(bytes).expect("reads")),
        BatchSize::SmallInput,
      );
    });
    group.bench_function(format!("write/{keys}_keys"), |bencher| {
      bencher.iter(|| {
        let mut writer: ChunkWriter = ChunkWriter::new();

        black_box(&effect).write(&mut writer).expect("writes");
        black_box(writer.buffer)
      });
    });
  }

  group.finish();
}

fn bench_playing(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("playing");
  let effect: PpeFile = effect(9);
  let time: f32 = 3.3;

  assert_ne!(effect.evaluate(time), effect.evaluate(0.0));
  assert_eq!(effect.find_refused_noise_granularity(), None);

  group.throughput(Throughput::Elements(1));
  group.bench_function("evaluate", |bencher| {
    bencher.iter(|| black_box(black_box(&effect).evaluate(black_box(time))));
  });
  group.bench_function("get_played_time/looped", |bencher| {
    bencher.iter(|| {
      black_box(black_box(&effect).get_played_time(black_box(Duration::from_millis(61_250)), AnimationPlayback::Looped))
    });
  });
  group.bench_function("find_refused_noise_granularity", |bencher| {
    bencher.iter(|| black_box(black_box(&effect).find_refused_noise_granularity()));
  });

  group.finish();
}

criterion_group!(benches, bench_file, bench_playing);
criterion_main!(benches);

//! Cost of reading, writing and evaluating one animated channel.

use std::hint::black_box;

use xray_animation_envelope::{
  AnimationBehavior, AnimationEnvelope, AnimationInterpolation, AnimationKey, AnimationShape,
};
use xray_chunk::{ChunkReader, ChunkWriter};
use xrf_bench::{BatchSize, Criterion, Throughput, bench_main};

/// Returns a channel of `keys` keys of one shape, a key every tenth of a second. 8 keys is about the median channel of
/// shipped motions and 128 about the 90th percentile; effects have 2 to 9.
fn envelope(keys: usize, shape: AnimationShape, behavior: AnimationBehavior) -> AnimationEnvelope {
  let envelope: AnimationEnvelope = AnimationEnvelope {
    behavior_before: behavior,
    behavior_after: behavior,
    keys: (0..keys)
      .map(|index| {
        let time: f32 = index as f32 * 0.1;

        AnimationKey {
          value: (time * 3.0).sin(),
          time,
          shape,
          interpolation: AnimationInterpolation {
            tension: 0.25,
            continuity: -0.5,
            bias: 0.125,
            parameters: [0.5, 0.25, 0.03, 0.2],
          },
        }
      })
      .collect(),
  };

  // The format quantises curve parameters, so use the channel as it reads back.
  AnimationEnvelope::read(&mut ChunkReader::from_vec(bytes(&envelope)).expect("reads")).expect("reads")
}

fn bytes(envelope: &AnimationEnvelope) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  envelope.write(&mut writer).expect("writes");

  writer.buffer
}

fn bench_file(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("file");

  for keys in [8, 128] {
    let envelope: AnimationEnvelope = envelope(keys, AnimationShape::Tcb, AnimationBehavior::Constant);
    let bytes: Vec<u8> = bytes(&envelope);

    assert_eq!(
      AnimationEnvelope::read(&mut ChunkReader::from_vec(bytes.clone()).expect("reads")).expect("reads"),
      envelope
    );

    group.throughput(Throughput::Bytes(bytes.len() as u64));
    group.bench_function(format!("read/{keys}_keys"), |bencher| {
      bencher.iter_batched(
        || ChunkReader::from_vec(bytes.clone()).expect("reads"),
        |mut reader| black_box(AnimationEnvelope::read(&mut reader).expect("reads")),
        BatchSize::SmallInput,
      );
    });
    group.bench_function(format!("write/{keys}_keys"), |bencher| {
      bencher.iter(|| {
        let mut writer: ChunkWriter = ChunkWriter::new();

        black_box(&envelope).write(&mut writer).expect("writes");
        black_box(writer.buffer)
      });
    });
  }

  group.finish();
}

fn bench_evaluate(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("evaluate");

  group.throughput(Throughput::Elements(1));

  for keys in [8, 128] {
    // Three quarters of the way through, where the span search has passed most of the keys.
    let time: f32 = (keys - 1) as f32 * 0.1 * 0.73;

    for (name, shape) in [
      ("tcb", AnimationShape::Tcb),
      ("linear", AnimationShape::Linear),
      ("timed_bezier", AnimationShape::TimedBezier),
    ] {
      let envelope: AnimationEnvelope = envelope(keys, shape, AnimationBehavior::Constant);

      assert_ne!(envelope.evaluate(time), envelope.evaluate(0.0));

      group.bench_function(format!("{name}/{keys}_keys"), |bencher| {
        bencher.iter(|| black_box(black_box(&envelope).evaluate(black_box(time))));
      });
    }

    // Past the last key, so the time wraps first.
    let repeated: AnimationEnvelope = envelope(keys, AnimationShape::Tcb, AnimationBehavior::Repeat);
    let past: f32 = time + (keys - 1) as f32 * 0.1 * 3.0;

    assert!((repeated.evaluate(past) - repeated.evaluate(time)).abs() < 1e-3);

    group.bench_function(format!("repeat/{keys}_keys"), |bencher| {
      bencher.iter(|| black_box(black_box(&repeated).evaluate(black_box(past))));
    });
  }

  group.finish();
}

bench_main!(bench_file, bench_evaluate);

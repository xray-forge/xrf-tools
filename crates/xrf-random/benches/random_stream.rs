//! What a decision's random numbers cost: the stream made for it, and what it draws.

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_random::{RandomAddress, RandomStream};

/// Entities per iteration, a crowded level's.
const ITEMS: u64 = 4096;

/// The address entity `entity` decides at.
fn address(entity: u64) -> RandomAddress {
  RandomAddress {
    domain: RandomAddress::domain("bench.random"),
    entity,
    step: 9_120,
    ordinal: 0,
  }
}

fn bench_random_stream(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("random_stream");
  // Bounds a pick is made among: a sound's takes, a squad's members, a percent.
  let bounds: [u64; 4] = [3, 7, 12, 100];
  let mut check: RandomStream = RandomStream::new(1, address(0));

  assert!((0..1_000).all(|_| check.below(bounds[1]) < bounds[1]));

  group.throughput(Throughput::Elements(ITEMS));
  group.bench_function("new_and_first", |bencher| {
    bencher.iter(|| {
      (0..ITEMS).fold(0, |sum: u64, entity| {
        sum.wrapping_add(RandomStream::new(black_box(1), address(black_box(entity))).next_u64())
      })
    });
  });
  group.bench_function("next_f32", |bencher| {
    let mut stream: RandomStream = RandomStream::new(1, address(0));

    bencher.iter(|| (0..ITEMS).map(|_| stream.next_f32()).sum::<f32>());
  });
  group.bench_function("below", |bencher| {
    let mut stream: RandomStream = RandomStream::new(1, address(0));

    bencher.iter(|| {
      (0..ITEMS as usize)
        .map(|index| stream.below(black_box(bounds[index % bounds.len()])))
        .sum::<u64>()
    });
  });
  group.finish();
}

criterion_group!(benches, bench_random_stream);
criterion_main!(benches);

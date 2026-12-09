//! What the allocators cost without a GPU: ranges of a span buffer taken and given back, and its queued writes gathered
//! into runs.
//!
//! - **Churn.** 256 ranges given back and taken again among 4096 held, as items leave a large level's scene and others
//!   come.
//! - **Runs.** The writes of 4096 changed records in scattered groups of 16 gathered into runs for the upload.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use xrf_renderer_core::{Span, SpanAllocator, SpanWrites};

/// Ranges held, and how many of them are given back and taken again.
const HELD: usize = 4096;
const CHURNED: usize = 256;

/// Records written, how many of them lie together, and the bytes of one.
const RECORDS: usize = 4096;
const GROUP: usize = 16;
const STRIDE: usize = 64;

/// Elements of the range `index` takes, between one and a few hundred as a scene's draws and places do.
fn count_of(index: usize) -> u32 {
  (index * 7919 % 509) as u32 + 1
}

/// An allocator holding every range, grown as it fills.
fn filled() -> (SpanAllocator, Vec<Span>) {
  let mut allocator: SpanAllocator = SpanAllocator::new(1 << 10);
  let spans: Vec<Span> = (0..HELD).map(|index| take(&mut allocator, count_of(index))).collect();

  (allocator, spans)
}

/// A range of `count` elements, the allocator grown where it has no room.
fn take(allocator: &mut SpanAllocator, count: u32) -> Span {
  if let Some(span) = allocator.allocate(count) {
    return span;
  }

  let capacity: u32 = allocator.get_grown_capacity(count);

  allocator.grow(capacity);
  allocator.allocate(count).expect("a grown allocator has room")
}

/// Gives back ranges spread over those held and takes others of the next sizes in their place.
fn churn(allocator: &mut SpanAllocator, spans: &mut Vec<Span>, round: usize) {
  for index in 0..CHURNED {
    let freed: Span = spans.swap_remove((index * 131 + round) % spans.len());

    allocator.free(freed);
  }

  for index in 0..CHURNED {
    spans.push(take(allocator, count_of(index + round)));
  }
}

/// The writes of records changed in groups lying apart, in no order.
fn scattered() -> SpanWrites {
  let mut writes: SpanWrites = SpanWrites::default();
  let groups: usize = RECORDS / GROUP;

  for index in 0..groups {
    let first: usize = index * 97 % groups * GROUP * 2;

    for record in 0..GROUP {
      writes.push(((first + record) * STRIDE) as u64, &[index as u8; STRIDE]);
    }
  }

  writes
}

fn bench_alloc(criterion: &mut Criterion) {
  let (mut allocator, mut spans): (SpanAllocator, Vec<Span>) = filled();

  // Grown as far as the churn takes it, so no round measured grows it again.
  for round in 0..64 {
    churn(&mut allocator, &mut spans, round);
  }

  assert_eq!(spans.len(), HELD, "every range given back is taken again");
  assert_eq!(
    scattered().take_runs().len(),
    RECORDS / GROUP,
    "each group goes up as one run"
  );

  let mut group = criterion.benchmark_group("alloc");
  let mut round: usize = 0;

  group.bench_function("churn", |bencher| {
    bencher.iter(|| {
      round = (round + 1) % 64;
      churn(&mut allocator, &mut spans, black_box(round));
    });
  });
  group.bench_function("runs", |bencher| {
    bencher.iter_batched_ref(scattered, SpanWrites::take_runs, BatchSize::SmallInput);
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_alloc
}
criterion_main!(benches);

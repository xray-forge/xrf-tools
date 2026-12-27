//! Allocator costs without a GPU.
//!
//! - **Churn.** 256 ranges freed and allocated again among 4096 held, as when items leave a large level's scene and
//!   others arrive.
//! - **Runs.** The writes of 4096 changed records, in scattered groups of 16, gathered into runs for the upload.

use std::hint::black_box;

use xrf_bench::{BatchSize, Criterion, bench_main};
use xrf_renderer_core::{Span, SpanAllocator, SpanWrites};

/// Ranges held, and how many are freed and allocated again.
const HELD: usize = 4096;
const CHURNED: usize = 256;

/// Records written, how many lie together, and the bytes of one.
const RECORDS: usize = 4096;
const GROUP: usize = 16;
const STRIDE: usize = 64;

/// Returns the element count of range `index`, between one and a few hundred, as in a scene's draws.
fn count_of(index: usize) -> u32 {
  (index * 7919 % 509) as u32 + 1
}

/// Creates an allocator holding every range, grown as it fills.
fn filled() -> (SpanAllocator, Vec<Span>) {
  let mut allocator: SpanAllocator = SpanAllocator::new(1 << 10);
  let spans: Vec<Span> = (0..HELD).map(|index| take(&mut allocator, count_of(index))).collect();

  (allocator, spans)
}

/// Allocates `count` elements, growing the allocator when it has no room.
fn take(allocator: &mut SpanAllocator, count: u32) -> Span {
  if let Some(span) = allocator.allocate(count) {
    return span;
  }

  let capacity: u32 = allocator.get_grown_capacity(count);

  allocator.grow(capacity);
  allocator.allocate(count).expect("a grown allocator has room")
}

/// Frees ranges spread over those held and allocates others of the next sizes.
fn churn(allocator: &mut SpanAllocator, spans: &mut Vec<Span>, round: usize) {
  for index in 0..CHURNED {
    let freed: Span = spans.swap_remove((index * 131 + round) % spans.len());

    allocator.free(freed);
  }

  for index in 0..CHURNED {
    spans.push(take(allocator, count_of(index + round)));
  }
}

/// Queues the writes of records changed in separate groups, in no order.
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

  // Grown as far as the churn needs, so no measured round grows it again.
  for round in 0..64 {
    churn(&mut allocator, &mut spans, round);
  }

  assert_eq!(spans.len(), HELD, "every range given back is taken again");

  let mut runs: usize = 0;

  scattered().take_runs(|_, _| runs += 1);
  assert_eq!(runs, RECORDS / GROUP, "each group goes up as one run");

  let mut group = criterion.benchmark_group("alloc");
  let mut round: usize = 0;

  group.bench_function("churn", |bencher| {
    bencher.iter(|| {
      round = (round + 1) % 64;
      churn(&mut allocator, &mut spans, black_box(round));
    });
  });
  group.bench_function("runs", |bencher| {
    bencher.iter_batched_ref(
      scattered,
      |writes| {
        writes.take_runs(|offset, bytes| {
          black_box((offset, bytes));
        });
      },
      BatchSize::SmallInput,
    );
  });
  group.finish();
}

bench_main!(bench_alloc);

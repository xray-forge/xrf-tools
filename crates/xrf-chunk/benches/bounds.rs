//! What a binary format pays before it trusts a count read from a file, and to narrow a length into its field.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_chunk::{DeclaredCount, FormatWidth};

/// Buffer sizes for the allocation shapes: a texture's level, a level's geometry, a large archive entry.
const BUFFER_SIZES: [usize; 3] = [64 * 1024, 4 * 1024 * 1024, 64 * 1024 * 1024];

/// Items per iteration in the per-call shapes.
const ITEMS: usize = 4096;

fn bench_capacity(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("capacity");

  for size in BUFFER_SIZES {
    group.throughput(Throughput::Bytes(size as u64));
    // Reserved and then filled, as a reader fills a declared count record by record.
    group.bench_with_input(BenchmarkId::new("reserve", size), &size, |bencher, size| {
      bencher.iter(|| {
        let mut buffer: Vec<u8> = DeclaredCount::new(black_box(*size as u64), "bench buffer")
          .reserve(*size as u64, 1)
          .expect("allocates");

        buffer.extend(std::iter::repeat_n(0xAB, *size));
        black_box(buffer)
      });
    });
  }

  let lengths: Vec<usize> = (0..ITEMS).map(|index| index * 13).collect();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("narrow", |bencher| {
    bencher.iter(|| {
      lengths
        .iter()
        .map(|length| u64::from(u32::narrow(black_box(*length), "bench length").expect("fits")))
        .sum::<u64>()
    });
  });

  group.finish();
}

criterion_group!(benches, bench_capacity);
criterion_main!(benches);

//! What rendering a size or a duration costs, as every report and listing line does.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_units::{format_bytes, format_bytes_pair, format_duration};

/// Values per iteration, about one listing's lines.
const ITEMS: u64 = 4096;

fn bench_units(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("units");
  // Every magnitude from bytes to gigabytes, and every duration branch from milliseconds to minutes.
  let sizes: Vec<u64> = (0..ITEMS).map(|index| index.pow(3) * 17).collect();
  let durations: Vec<Duration> = (0..ITEMS)
    .map(|index| Duration::from_millis(index.pow(2) * 7))
    .collect();

  assert_eq!(format_bytes(sizes[1]), "17 B");
  assert_eq!(format_duration(durations[ITEMS as usize - 1]), "1956 m 23 s");

  group.throughput(Throughput::Elements(ITEMS));
  group.bench_function("format_bytes", |bencher| {
    bencher.iter(|| {
      sizes
        .iter()
        .map(|size| format_bytes(black_box(*size)).len())
        .sum::<usize>()
    });
  });
  group.bench_function("format_bytes_pair", |bencher| {
    bencher.iter(|| {
      sizes
        .iter()
        .map(|size| format_bytes_pair(black_box(*size), black_box(size / 3)).0.len())
        .sum::<usize>()
    });
  });
  group.bench_function("format_duration", |bencher| {
    bencher.iter(|| {
      durations
        .iter()
        .map(|duration| format_duration(black_box(*duration)).len())
        .sum::<usize>()
    });
  });

  group.finish();
}

criterion_group!(benches, bench_units);
criterion_main!(benches);

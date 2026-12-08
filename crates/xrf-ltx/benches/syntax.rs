//! What reading a field's text as the engine reads a value costs, per value.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_ltx::{fold_section_name, is_value_kept, read_engine_bool, read_engine_float, read_engine_floats};

fn bench_syntax(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("syntax");

  assert_eq!(read_engine_floats("0.25, -1.5, 3e2", 3), vec![0.25, -1.5, 300.0]);
  assert_eq!(read_engine_float("-12.375"), -12.375);
  assert!(read_engine_bool("True"));
  assert!(is_value_kept("{+info} walker@2, walker@1"));
  assert_eq!(fold_section_name("Wpn_AK74"), "wpn_ak74");

  group.bench_function("read_engine_floats", |bencher| {
    bencher.iter(|| black_box(read_engine_floats(black_box("0.25, -1.5, 3e2"), 3)));
  });
  group.bench_function("read_engine_float", |bencher| {
    bencher.iter(|| black_box(read_engine_float(black_box("-12.375"))));
  });
  group.bench_function("read_engine_bool", |bencher| {
    bencher.iter(|| black_box(read_engine_bool(black_box("True"))));
  });
  group.bench_function("is_value_kept", |bencher| {
    bencher.iter(|| black_box(is_value_kept(black_box("{+info} walker@2, walker@1"))));
  });
  // Most names are written in lower case already, which the fold hands back borrowed.
  group.bench_function("fold_section_name/lower", |bencher| {
    bencher.iter(|| black_box(fold_section_name(black_box("wpn_ak74"))));
  });
  group.bench_function("fold_section_name/mixed", |bencher| {
    bencher.iter(|| black_box(fold_section_name(black_box("Wpn_AK74"))));
  });

  group.finish();
}

criterion_group!(benches, bench_syntax);
criterion_main!(benches);

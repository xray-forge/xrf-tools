//! Cost of normalizing a logical path, both when it is already canonical and when it is rewritten.

use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, bench_main};
use xrf_vfs::XrayLogicalPath;

/// Component depths: a config is two deep, a level mesh four or five, and ten shows growth past the usual range.
const DEPTHS: [usize; 3] = [2, 5, 10];

/// Returns a path in canonical form: lower case, backslashes, no leading or trailing separator.
fn canonical_path(depth: usize) -> String {
  (0..depth)
    .map(|index| format!("segment_{index:02}"))
    .collect::<Vec<_>>()
    .join("\\")
}

/// Returns the same path with forward slashes and mixed case, so every branch of the rewrite runs.
fn rewritable_path(depth: usize) -> String {
  (0..depth)
    .map(|index| format!("Segment_{index:02}"))
    .collect::<Vec<_>>()
    .join("/")
}

fn bench_normalization(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("path_normalization");

  for depth in DEPTHS {
    let canonical: String = canonical_path(depth);
    let rewritable: String = rewritable_path(depth);

    group.bench_with_input(BenchmarkId::new("canonical", depth), &canonical, |bencher, path| {
      bencher.iter(|| black_box(XrayLogicalPath::normalize(black_box(path)).expect("a valid logical path")));
    });

    group.bench_with_input(BenchmarkId::new("rewritten", depth), &rewritable, |bencher, path| {
      bencher.iter(|| black_box(XrayLogicalPath::normalize(black_box(path)).expect("a valid logical path")));
    });
  }

  group.finish();
}

bench_main!(bench_normalization);

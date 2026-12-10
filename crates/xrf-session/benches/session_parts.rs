//! What a request pays to reach a part already built, and what a commit pays to carry a session's parts along.

use std::hint::black_box;
use std::sync::Arc;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_session::{SessionPart, SessionParts};
use xrf_vfs::{XrayInputRecord, XrayLookupScope, XraySearch, XrayVfs};

/// Files a part was read from.
const INPUTS: usize = 1024;

struct BenchPart;

impl SessionPart for BenchPart {
  type Value = Arc<u32>;

  const NAME: &'static str = "bench";
}

fn bench_session_parts(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("session_parts");
  // Nothing is mounted: an absent file is an input as any other, answered without touching a disk.
  let search: XraySearch = XraySearch::new(XrayVfs::new()).with_search_path("root", XrayLookupScope::all());
  let inputs: XrayInputRecord = XrayInputRecord::new();
  let recording: XraySearch = search.clone().with_recording(&inputs);

  for index in 0..INPUTS {
    let path: String = format!("meshes\\dynamics\\box\\box_{index}.ogf");

    assert!(recording.find(&path).expect("the path is one the game reads").is_none());
  }

  assert_eq!(inputs.len(), INPUTS);

  let parts: SessionParts = SessionParts::new().with::<BenchPart>(Arc::new(1), inputs);

  group.bench_function("get_or_record_built", |bencher| {
    bencher.iter(|| parts.get_or_record::<BenchPart>(black_box(&search), |_| unreachable!("the part is kept")));
  });
  group.throughput(Throughput::Elements(INPUTS as u64));
  group.bench_function("to_current", |bencher| {
    bencher.iter(|| parts.to_current(black_box(search.get_vfs())));
  });
  group.finish();
}

criterion_group!(benches, bench_session_parts);
criterion_main!(benches);

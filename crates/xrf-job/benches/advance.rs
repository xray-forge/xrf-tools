//! Cost of reporting progress to the loop that reports it.
//!
//! Every worker calls `advance` once per unit in its hottest loop, and each call of a watched job reads the clock.

use std::sync::Arc;
use std::time::Duration;

use xrf_bench::{Criterion, bench_main};
use xrf_job::{JobHandle, JobProgress, JobScope, NoopSink, ProgressSink};

/// Counts snapshots, so an emission cannot be optimized away.
#[derive(Default)]
struct CountingSink {
  reported: std::sync::atomic::AtomicUsize,
}

impl ProgressSink for CountingSink {
  fn report(&self, _: &JobProgress) {
    self.reported.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
  }
}

fn advance(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("advance");

  // Reporting is off, as in the library default, so the emission path is never entered.
  group.bench_function("inert", |bencher| {
    let job: JobHandle = JobHandle::inert();
    let writing: JobScope = job.enter("write", Some(u64::MAX));

    bencher.iter(|| writing.advance());
  });

  // The interval is the production default, so almost every call reads the clock and returns.
  group.bench_function("watched", |bencher| {
    let job: JobHandle = JobHandle::with_interval(Arc::new(NoopSink), Duration::from_millis(100));
    let writing: JobScope = job.enter("write", Some(u64::MAX));

    bencher.iter(|| writing.advance());
  });

  // Builds a snapshot and hands it to the sink on every call; production does this at most ten times a second.
  group.bench_function("emitting", |bencher| {
    let job: JobHandle = JobHandle::with_interval(Arc::new(CountingSink::default()), Duration::ZERO);
    let writing: JobScope = job.enter("write", Some(u64::MAX));

    bencher.iter(|| writing.advance());
  });

  // Sequential work such as packing also names its entry, at an allocation and a lock per entry.
  group.bench_function("naming the entry", |bencher| {
    let job: JobHandle = JobHandle::with_interval(Arc::new(NoopSink), Duration::from_millis(100));
    let writing: JobScope = job.enter("write", Some(u64::MAX));

    bencher.iter(|| {
      job.set_detail(Some(String::from("meshes/actors/stalker/stalker_neutral_nauchniy.ogf")));
      writing.advance();
    });
  });

  group.finish();
}

bench_main!(advance);

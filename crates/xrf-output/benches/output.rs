//! What a message costs a run that mutes it, and what keeping a parallel sweep's messages in order adds to each unit.

use std::hint::black_box;
use std::sync::Arc;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_output::{NoopOutput, OutputOptions, OutputSequence, OutputSlot, OutputVerbosity};

/// Messages, or units of work with one message each, per iteration.
const ITEMS: usize = 4096;

fn bench_output(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("output");
  let output: OutputOptions = OutputOptions::new(Arc::new(NoopOutput), OutputVerbosity::Normal);

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("muted", |bencher| {
    bencher.iter(|| {
      for index in 0..ITEMS {
        xrf_output::verbose!(black_box(&output), "Well-formed: {index}");
      }
    });
  });
  group.bench_function("sequence", |bencher| {
    bencher.iter(|| {
      let sequence: OutputSequence = OutputSequence::new(black_box(&output), ITEMS);

      for index in 0..ITEMS {
        let slot: OutputSlot<'_> = sequence.new_slot(index);

        xrf_output::info!(slot.get_output(), "Ogf visual written into {index}");
      }
    });
  });
  group.finish();
}

criterion_group!(benches, bench_output);
criterion_main!(benches);

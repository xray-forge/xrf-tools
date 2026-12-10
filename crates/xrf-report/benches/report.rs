//! What finalizing a check costs when a broken tree gives it thousands of findings, in the order its workers found them.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, Throughput, criterion_group, criterion_main};
use xrf_report::{CheckId, CheckReport, Finding, RuleId};

/// Findings per iteration.
const ITEMS: usize = 4096;

/// Creates findings of four rules on files of one tree, no two neighbours in report order.
fn create_findings() -> Vec<Finding> {
  (0..ITEMS)
    .map(|index| {
      // Odd, so the step visits every index once.
      let file: usize = index * 2731 % ITEMS;

      Finding::failure(
        RuleId::of_static(["textures.missing", "textures.read", "textures.bump", "textures.format"][file % 4]),
        Some(format!("textures\\act\\act_stalker_{:04}.dds", file / 4)),
        "Referenced texture was not found",
      )
    })
    .collect()
}

fn bench_report(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("report");
  let findings: Vec<Finding> = create_findings();

  group.throughput(Throughput::Elements(ITEMS as u64));
  group.bench_function("judge", |bencher| {
    bencher.iter_batched(
      || findings.clone(),
      |findings| CheckReport::judge(CheckId::of_static("textures"), None, black_box(findings)),
      BatchSize::LargeInput,
    );
  });
  group.bench_function("create_findings", |bencher| bencher.iter(create_findings));
  group.finish();
}

criterion_group!(benches, bench_report);
criterion_main!(benches);

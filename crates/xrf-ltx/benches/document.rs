//! What scanning one file into its statements and rendering them back as canonical text costs.

use std::hint::black_box;

use xrf_bench::{BenchmarkId, Criterion, SyntheticConfig, Throughput, bench_main};
use xrf_ltx::{Ltx, LtxDocument};

/// Section counts to generate, spanning a single config up to a large one.
const SECTION_COUNTS: [usize; 3] = [64, 512, 4096];

fn bench_document(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("document");

  for sections in SECTION_COUNTS {
    let text: String = SyntheticConfig::render(sections);
    let statements: usize = sections * (SyntheticConfig::FIELDS + 2);

    assert_eq!(
      Ltx::read_document_from_str(&text)
        .expect("the generated config to parse")
        .get_items()
        .len(),
      statements,
      "one statement a comment, header and field line"
    );

    group.throughput(Throughput::Bytes(text.len() as u64));
    group.bench_with_input(BenchmarkId::new("parse", sections), &text, |bencher, text| {
      bencher.iter(|| black_box(Ltx::read_document_from_str(black_box(text))));
    });
    group.bench_with_input(
      BenchmarkId::new("parse_preserving_source", sections),
      &text,
      |bencher, text| {
        bencher.iter(|| black_box(Ltx::read_document_from_str_preserving_source(black_box(text))));
      },
    );

    // A second scan that builds no config, so a command that verifies and formats scans twice.
    let formatted: String = Ltx::format_from_str(&text).expect("the generated config to format");
    let document: LtxDocument = Ltx::read_document_from_str(&formatted).expect("the formatted config to parse");

    assert_eq!(
      document.get_items().len(),
      statements,
      "formatting to keep every statement"
    );
    assert!(Ltx::is_formatted(formatted.as_bytes()).expect("the formatted config to read"));

    group.bench_with_input(BenchmarkId::new("format", sections), &text, |bencher, text| {
      bencher.iter(|| black_box(Ltx::format_from_str(black_box(text))));
    });
    group.bench_with_input(
      BenchmarkId::new("is_formatted", sections),
      &formatted,
      |bencher, formatted| {
        bencher.iter(|| black_box(Ltx::is_formatted(black_box(formatted.as_bytes()))));
      },
    );
  }

  group.finish();
}

bench_main!(bench_document);

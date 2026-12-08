//! What scanning one file into its statements and rendering them back as canonical text costs.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_ltx::{Ltx, LtxDocument};

/// Section counts to generate, spanning a single config up to a large one.
const SECTION_COUNTS: [usize; 3] = [64, 512, 4096];

/// Fields per generated section, near what weapon and item sections carry.
const FIELDS_PER_SECTION: usize = 12;

/// A config of `sections` sections shaped like the real thing: a comment and a parent per section, and values wide
/// enough to be worth slicing rather than copying.
fn synthetic_config(sections: usize) -> String {
  let mut text: String = String::new();

  for section in 0..sections {
    text.push_str(&format!("; section {section} generated for the benchmark\n"));
    text.push_str(&format!("[sect_{section:05}]:sect_base\n"));

    for field in 0..FIELDS_PER_SECTION {
      text.push_str(&format!("field_{field:02} = value_{section:05}_{field:02}_padding\n"));
    }

    text.push('\n');
  }

  text
}

fn bench_document(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("document");

  for sections in SECTION_COUNTS {
    let text: String = synthetic_config(sections);
    let statements: usize = sections * (FIELDS_PER_SECTION + 2);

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

criterion_group!(benches, bench_document);
criterion_main!(benches);

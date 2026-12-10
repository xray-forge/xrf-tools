//! What reading a log file back as records costs, over a file of a long session's shape.

use std::hint::black_box;
use std::io::Cursor;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use log::{Level, Record};
use xrf_logging::{LogLayout, LogRecord, LogRecords, LogTimestamp};

/// Records in the log, a few hours of a game's session.
const RECORDS: u64 = 10_000;

/// One record in this many is an error with a backtrace under it.
const ERROR_STEP: u64 = 100;

/// Lines under an error's first.
const ERROR_FRAMES: u64 = 40;

fn create_log() -> String {
  (0..RECORDS)
    .map(|index| {
      let is_error: bool = index.is_multiple_of(ERROR_STEP);
      let text: String = if is_error {
        (0..ERROR_FRAMES).fold(format!("Sector {index} failed"), |text, frame| {
          format!("{text}\n  {frame:>2}: xrf_game::loop::step::{frame}")
        })
      } else {
        format!("Squad {index} moved from smart terrain zat_b{} in 12 ms", index % 100)
      };

      LogLayout::format_line(
        &Record::builder()
          .level(if is_error { Level::Error } else { Level::Info })
          .target("xrf_game_simulation::alife")
          .args(format_args!("{text}"))
          .build(),
        &LogTimestamp::of_unix_millis(1_795_910_400_000 + index),
      )
    })
    .collect()
}

fn bench_reading(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("read");
  let log: String = create_log();
  let count = || -> usize {
    LogRecords::new(Cursor::new(black_box(log.as_bytes())), 0)
      .map(|record: LogRecord| record.count_lines())
      .sum()
  };

  assert_eq!(
    count() as u64,
    RECORDS + RECORDS / ERROR_STEP * ERROR_FRAMES,
    "every line belongs to a record"
  );

  group.throughput(Throughput::Bytes(log.len() as u64));
  group.bench_function("session", |bencher| bencher.iter(count));
  group.finish();
}

criterion_group!(benches, bench_reading);
criterion_main!(benches);

//! What a record costs the thread that logs it, dropped by its level or written, with an application's tail and watches
//! over it, and what a companion log's line costs.
//!
//! The process logger writes every record to stderr too, so run it with `2>/dev/null`: a terminal would be what is
//! measured.

use std::hint::black_box;
use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;

use criterion::{Criterion, criterion_group, criterion_main};
use log::{Level, LevelFilter, Record};
use xrf_logging::{LogFilter, LogLayout, LogLevels, LogRun, LogSetup, LogTail, LogTimestamp, LogWatch, LogWatches};
use xrf_testing::GeneratedResources;

/// The target every measured record is logged by.
const TARGET: &str = "xrf_game::session";

/// Records the tail holds between takes, as the game's does.
const TAIL_RECORDS: usize = 200;

/// A panic's shape: a message and a backtrace of twenty frames, each with its place.
fn create_backtrace() -> String {
  (0..20).fold(
    String::from("Panicked on thread 'main' at src/loop.rs:7:5: the reason"),
    |text, frame| {
      format!("{text}\n  {frame:>2}: xrf_game::loop::step::{frame}\n             at ./src/loop.rs:{frame}:5")
    },
  )
}

fn bench_records(criterion: &mut Criterion) {
  let directory: PathBuf = GeneratedResources::path("benches/logging");
  let levels: Arc<LogLevels> = Arc::new(LogLevels::new(LogFilter::from_environment()));
  let tail: Arc<LogTail> = Arc::new(LogTail::new(Level::Info, TAIL_RECORDS));
  let watches: Arc<LogWatches> = Arc::new(LogWatches::default());
  let run: LogRun = LogSetup {
    application: "xrf-logging-bench",
    version: String::from("0"),
    directories: vec![directory],
    levels: Arc::clone(&levels),
    tail: Some(Arc::clone(&tail)),
    watches: Some(Arc::clone(&watches)),
  }
  .install()
  .expect("the log opens");
  let mut group = criterion.benchmark_group("record");

  levels
    .set(Some(TARGET), Some(LevelFilter::Debug))
    .expect("the target's level is set");
  // Another target at trace keeps `log`'s own ceiling from dropping the record before the levels are asked.
  levels
    .set(Some("xrf_audio"), Some(LevelFilter::Trace))
    .expect("the other target's level is set");

  group.bench_function("dropped", |bencher| {
    bencher.iter(|| log::trace!(target: TARGET, "Actor at {} of {}", black_box(17), black_box("zaton")));
  });
  group.bench_function("written", |bencher| {
    bencher.iter(|| log::debug!(target: TARGET, "Actor at {} of {}", black_box(17), black_box("zaton")));
  });
  group.bench_function("written_and_kept", |bencher| {
    bencher.iter(|| log::info!(target: TARGET, "Actor at {} of {}", black_box(17), black_box("zaton")));
  });

  let watch: LogWatch = watches.arm("no record says this", None, Waker::noop().clone());

  group.bench_function("written_kept_and_watched", |bencher| {
    bencher.iter(|| log::info!(target: TARGET, "Actor at {} of {}", black_box(17), black_box("zaton")));
  });
  group.finish();

  assert!(watch.take_met().is_none());
  assert_eq!(tail.take().entries.len(), TAIL_RECORDS, "the records reached the tail");
  assert!(
    run.log.file.metadata().expect("the log is there").len() > 0,
    "the records reached the file"
  );
}

fn bench_lines(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("line");
  let stamp: LogTimestamp = LogTimestamp::of_unix_millis(1_795_910_400_000);
  let backtrace: String = create_backtrace();

  for (name, text) in [("short", "Level 'zaton' opened in 312 ms"), ("backtrace", &backtrace)] {
    group.bench_function(name, |bencher| {
      bencher.iter(|| {
        LogLayout::format_line(
          &Record::builder()
            .level(Level::Info)
            .target(TARGET)
            .args(format_args!("{}", black_box(text)))
            .build(),
          &stamp,
        )
      });
    });
  }

  group.finish();
}

criterion_group!(benches, bench_records, bench_lines);
criterion_main!(benches);

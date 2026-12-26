//! Cost of an unpack and of a directory extraction.
//!
//! Each runs on one worker, which shows the cost per entry, and on the whole host, which shows the time of a real run.
//! Payloads are stored, so the filesystem work is measured and not the decoder. Depth varies because reaching a
//! destination costs a step per path component.

use std::hint::black_box;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Duration;

use xrf_archive::ArchiveProject;
use xrf_archive_pack::{
  ArchiveExtractDirectoryResult, ArchiveExtractOptions, ArchivePackConfig, ArchivePacker, ArchiveUnpackResult,
  ArchiveUnpacker,
};
use xrf_bench::{BatchSize, BenchmarkId, Criterion, bench_main};
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedResources;

/// Entries per archive, the same at every depth.
const ENTRY_COUNT: usize = 512;

/// Directory depths of an entry: a flat tree, and about the depth of a level asset.
const DEPTHS: [usize; 2] = [1, 4];

/// Payload bytes per entry, small enough that writing them does not dominate.
const PAYLOAD_SIZE: usize = 256;

/// Returns a width of one worker, which shows the cost per entry.
fn one_worker() -> NonZeroUsize {
  NonZeroUsize::new(1).expect("one is not zero")
}

/// Writes a source tree of `ENTRY_COUNT` entries, each `depth` directories below the root.
///
/// The entries are `.dds`, which the packer stores; it would compress `.ltx`, and decoding would hide the filesystem
/// work.
fn create_source_tree(scope: &str, depth: usize) -> PathBuf {
  let root: PathBuf =
    GeneratedResources::create_dir(&format!("bench/{scope}/source")).expect("a source tree can be replaced");

  let payload: Vec<u8> = vec![0x41; PAYLOAD_SIZE];

  for index in 0..ENTRY_COUNT {
    let mut path: PathBuf = root.clone();

    // Several directories at each level, so no single directory holds every entry.
    for level in 0..depth {
      path.push(format!("level_{level}_{:02}", index % 8));
    }

    xrf_fs::create_dir_all(&path).expect("a source directory can be created");
    xrf_fs::write(path.join(format!("entry_{index:04}.dds")), &payload).expect("a source entry can be written");
  }

  root
}

/// Packs a source tree into its own volume set and opens it.
fn create_project(scope: &str, depth: usize) -> ArchiveProject {
  let source: PathBuf = create_source_tree(scope, depth);
  let destination: PathBuf = GeneratedResources::path(&format!("bench/{scope}/db"));

  if destination.exists() {
    xrf_fs::remove_dir_all(&destination).expect("a destination can be replaced");
  }

  let config: ArchivePackConfig = ArchivePackConfig::new(&source, &destination, "bench");

  ArchivePacker::pack(&config).expect("a synthetic tree packs");

  ArchiveProject::new(&destination).expect("a packed set opens")
}

/// Returns an empty destination for one iteration.
fn reset_destination(scope: &str) -> PathBuf {
  let path: PathBuf = GeneratedResources::path(&format!("bench/{scope}/out"));

  if path.exists() {
    xrf_fs::remove_dir_all(&path).expect("a destination can be emptied");
  }

  path
}

/// Returns the pool widths each operation is timed at: one worker and the whole host.
fn widths() -> [(&'static str, ExecutionRequest); 2] {
  [
    ("sequential", ExecutionRequest::Workers(one_worker())),
    ("auto", ExecutionRequest::Auto),
  ]
}

fn bench_unpack(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("archive_unpack");

  // Each iteration writes hundreds of files, so a few samples are enough.
  group.sample_size(10);
  group.warm_up_time(Duration::from_secs(1));

  for depth in DEPTHS {
    let scope: String = format!("depth_{depth}");
    let project: ArchiveProject = create_project(&scope, depth);

    // The archive must hold the entries its label names.
    assert_eq!(
      project.count_files(),
      ENTRY_COUNT,
      "the synthetic archive holds every entry"
    );

    for (width, request) in widths() {
      group.bench_with_input(
        BenchmarkId::new(format!("unpack_{width}"), depth),
        &scope,
        |bencher, scope| {
          bencher.iter_batched(
            || reset_destination(scope),
            |destination: PathBuf| {
              let result: ArchiveUnpackResult = request
                .resolve()
                .install(|| {
                  ArchiveUnpacker::unpack_opt(
                    &project,
                    black_box::<&Path>(&destination),
                    ArchiveExtractOptions::default(),
                  )
                })
                .expect("the pool starts")
                .expect("a synthetic archive unpacks");

              // Reading the count also keeps the work from being optimized away.
              assert_eq!(result.files_unpacked, ENTRY_COUNT, "every entry was written");

              black_box(result)
            },
            BatchSize::PerIteration,
          );
        },
      );

      // Unpacks over an earlier unpack, so every file is replaced.
      group.bench_with_input(
        BenchmarkId::new(format!("replace_{width}"), depth),
        &scope,
        |bencher, scope| {
          let destination: PathBuf = reset_destination(scope);
          let unpack = || -> ArchiveUnpackResult {
            request
              .resolve()
              .install(|| {
                ArchiveUnpacker::unpack_opt(
                  &project,
                  black_box::<&Path>(&destination),
                  ArchiveExtractOptions::default().with_forced(true),
                )
              })
              .expect("the pool starts")
              .expect("a synthetic archive unpacks")
          };

          unpack();
          bencher.iter(unpack);
        },
      );

      // The whole tree, and one of the eight directories at its top.
      for (label, prefix, expected) in [
        ("extract_all", "", ENTRY_COUNT),
        ("extract_prefix", "level_0_00", ENTRY_COUNT / 8),
      ] {
        group.bench_with_input(
          BenchmarkId::new(format!("{label}_{width}"), depth),
          &scope,
          |bencher, scope| {
            bencher.iter_batched(
              || reset_destination(scope),
              |destination: PathBuf| {
                let result: ArchiveExtractDirectoryResult = request
                  .resolve()
                  .install(|| ArchiveUnpacker::extract_directory(&project, prefix, black_box::<&Path>(&destination)))
                  .expect("the pool starts")
                  .expect("a synthetic archive extracts");

                assert_eq!(result.extracted_count, expected, "every selected entry was written");

                black_box(result)
              },
              BatchSize::PerIteration,
            );
          },
        );
      }
    }
  }

  group.finish();
}

bench_main!(bench_unpack);

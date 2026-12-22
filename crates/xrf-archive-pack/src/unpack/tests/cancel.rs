//! An unpack stopped part way.

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use xrf_archive::ArchiveProject;
use xrf_job::{ExecutionRequest, JobHandle, JobOutcome, JobProgress, ProgressSink};

use super::fixtures::{Entry, create_project, create_temporary_directory, list_files};
use crate::unpack::{ArchiveExtractOptions, ArchiveUnpackResult, ArchiveUnpacker};

/// Stops the run it watches as soon as one entry has been written.
#[derive(Default)]
struct CancelOnFirstEntry {
  job: OnceLock<JobHandle>,
  is_cancelled: AtomicBool,
}

impl ProgressSink for CancelOnFirstEntry {
  fn report(&self, progress: &JobProgress) {
    let is_writing: bool = progress
      .scopes
      .iter()
      .any(|scope| scope.id == ArchiveExtractOptions::PHASE_WRITE && scope.completed > 0);

    if is_writing && !self.is_cancelled.swap(true, Ordering::Relaxed) {
      self.job.get().expect("the sink is given its job").cancel();
    }
  }
}

/// The files a stopped run counts are whole and in place, and nothing staged is left beside them.
#[test]
fn a_run_stopped_part_way_keeps_the_files_it_finished() {
  const NAMES: [&str; 32] = [
    "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "b0", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "c0", "c1", "c2",
    "c3", "c4", "c5", "c6", "c7", "d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7",
  ];

  let directory: PathBuf = create_temporary_directory("cancelled-part-way");
  let project: ArchiveProject = create_project(&directory, &NAMES.map(|name| Entry::stored(name, b"[section]")));
  let out: PathBuf = directory.join("out");
  let sink: Arc<CancelOnFirstEntry> = Arc::default();
  let job: JobHandle = JobHandle::with_interval(Arc::<CancelOnFirstEntry>::clone(&sink), Duration::ZERO);

  assert!(sink.job.set(job.clone()).is_ok());

  let result: ArchiveUnpackResult = ExecutionRequest::Workers(NonZeroUsize::new(1).expect("a non-zero worker count"))
    .resolve()
    .install(|| ArchiveUnpacker::unpack_opt(&project, &out, ArchiveExtractOptions::default().with_job(job)))
    .expect("the pool starts")
    .expect("a stopped run reports rather than fails");
  let files: Vec<String> = list_files(&out);

  assert_eq!(result.outcome, JobOutcome::Cancelled);
  assert!((1..NAMES.len()).contains(&result.files_unpacked), "{files:?}");
  assert_eq!(files.len(), result.files_unpacked);
  assert!(files.iter().all(|name| NAMES.contains(&name.as_str())), "{files:?}");

  for name in &files {
    assert_eq!(xrf_fs::read(out.join(name)).expect("a file"), b"[section]");
  }
}

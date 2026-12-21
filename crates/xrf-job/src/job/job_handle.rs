use std::sync::Arc;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};

use crate::job::{JobScope, JobState};
use crate::progress::{JobProgress, NoopSink, ProgressSink, ProgressUnit};
use crate::span::{JobSpan, SpanRecord};

/// A job's progress, its cancellation and the spans of its work, as one thing an operation is handed.
#[derive(Clone)]
pub struct JobHandle {
  state: Arc<JobState>,
  /// Shared by its clones and the handles of [`Self::without_progress`]; [`Self::recording_spans`] starts another.
  spans: Arc<SpanRecord>,
}

impl JobHandle {
  /// How often a running job reports, at most.
  pub const DEFAULT_PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

  /// A job reporting to `sink`, at the default interval.
  pub fn new(sink: Arc<dyn ProgressSink>) -> Self {
    Self::with_interval(sink, Self::DEFAULT_PROGRESS_INTERVAL)
  }

  /// A job reporting to `sink` no more often than `interval`.
  pub fn with_interval(sink: Arc<dyn ProgressSink>, interval: Duration) -> Self {
    Self::of(JobState::new(sink, true, interval))
  }

  /// A job that reports nowhere, though whoever holds it can still cancel it.
  pub fn inert() -> Self {
    Self::of(JobState::new(
      Arc::new(NoopSink),
      false,
      Self::DEFAULT_PROGRESS_INTERVAL,
    ))
  }

  /// The same run, reporting nothing: cancelling either handle cancels both and their clocks agree, but scopes, units
  /// and detail given to this one reach no sink. Its spans are recorded with this one's.
  pub fn without_progress(&self) -> Self {
    Self {
      state: Arc::new(self.state.without_progress()),
      spans: Arc::clone(&self.spans),
    }
  }

  /// The same run, its spans recorded apart: progress, cancellation and the clock are this one's, and
  /// [`Self::take_spans`] on it answers only the spans closed through it, its clones and its handles without progress.
  pub fn recording_spans(&self) -> Self {
    Self {
      state: Arc::clone(&self.state),
      spans: Arc::default(),
    }
  }

  /// Runs `work` as the span `name`: a profiler zone on this thread while it runs, then recorded with when it started
  /// and how long it ran. Work run beside it records its own spans, so spans may overlap.
  #[track_caller]
  pub fn in_span<T>(&self, name: &str, work: impl FnOnce() -> T) -> T {
    let _zone: xrf_profiler::Scope = xrf_profiler::Scope::enter(name);
    let opened: u64 = self.spans.open();
    let start: Duration = self.state.elapsed();
    let value: T = work();

    self.spans.close(
      opened,
      JobSpan {
        name: name.to_owned(),
        start,
        duration: self.state.elapsed().saturating_sub(start),
      },
    );

    value
  }

  /// The spans closed so far through this handle's record, in the order they started, leaving the record empty.
  pub fn take_spans(&self) -> Vec<JobSpan> {
    self.spans.take()
  }

  /// Enter a scope, reporting it until the returned scope is dropped.
  pub fn enter(&self, id: impl Into<String>, total: Option<u64>) -> JobScope {
    JobState::enter(&self.state, id, total)
  }

  /// Enter a scope whose counts are bytes rather than things.
  pub fn enter_bytes(&self, id: impl Into<String>, total: Option<u64>) -> JobScope {
    JobState::enter_with_unit(&self.state, id, total, ProgressUnit::Bytes)
  }

  /// Name what the job is on right now, or clear it.
  pub fn set_detail(&self, detail: Option<String>) {
    self.state.set_detail(detail);
  }

  /// Ask the job to stop at its next safe boundary.
  pub fn cancel(&self) {
    self.state.cancel();
  }

  /// Whether stopping has been asked for.
  pub fn is_cancelled(&self) -> bool {
    self.state.is_cancelled()
  }

  /// The same question as an error, for a loop that stops by returning one.
  pub fn check_cancelled(&self) -> XrfResult<()> {
    if self.is_cancelled() {
      return Err(XrfError::cancelled("job was cancelled"));
    }

    Ok(())
  }

  /// How long the run has taken so far.
  pub fn elapsed(&self) -> Duration {
    self.state.elapsed()
  }

  /// Says where this job has got to, if it has not said so recently.
  pub fn report_if_due(&self) {
    self.state.report_if_due();
  }

  /// What a watcher would be told right now, whether or not an emission is due.
  pub fn get_progress(&self) -> Option<JobProgress> {
    let progress: JobProgress = self.state.describe();

    (!progress.scopes.is_empty()).then_some(progress)
  }
}

impl JobHandle {
  fn of(state: JobState) -> Self {
    Self {
      state: Arc::new(state),
      spans: Arc::default(),
    }
  }
}

impl Default for JobHandle {
  /// A job that reports nowhere, so a caller assembling options without one is not silently given a watcher.
  fn default() -> Self {
    Self::inert()
  }
}

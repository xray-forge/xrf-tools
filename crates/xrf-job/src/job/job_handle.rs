use std::sync::Arc;
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};

use crate::job::{JobScope, JobState};
use crate::progress::{JobProgress, NoopSink, ProgressSink, ProgressUnit};
use crate::span::{JobSpan, SpanRecord};

/// Handle of one run, through which an operation reports progress, checks for cancellation and records spans.
#[derive(Clone)]
pub struct JobHandle {
  state: Arc<JobState>,
  /// Record shared with clones and [`Self::without_progress`] handles; [`Self::recording_spans`] starts another.
  spans: Arc<SpanRecord>,
}

impl JobHandle {
  /// Shortest time between two throttled reports.
  pub const DEFAULT_PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

  /// Creates a job reporting to `sink` at the default interval.
  pub fn new(sink: Arc<dyn ProgressSink>) -> Self {
    Self::with_interval(sink, Self::DEFAULT_PROGRESS_INTERVAL)
  }

  /// Creates a job reporting units to `sink` at most once per `interval`; zero reports every unit.
  pub fn with_interval(sink: Arc<dyn ProgressSink>, interval: Duration) -> Self {
    Self::of(JobState::new(sink, true, interval))
  }

  /// Creates a job that reports nowhere but can still be cancelled.
  pub fn inert() -> Self {
    Self::of(JobState::new(
      Arc::new(NoopSink),
      false,
      Self::DEFAULT_PROGRESS_INTERVAL,
    ))
  }

  /// Returns a handle of the same run whose scopes, units and detail reach no sink. Cancellation, clock and spans are
  /// shared.
  pub fn without_progress(&self) -> Self {
    Self {
      state: Arc::new(self.state.without_progress()),
      spans: Arc::clone(&self.spans),
    }
  }

  /// Returns a handle of the same run with its own span record. Progress, cancellation and clock are shared.
  pub fn recording_spans(&self) -> Self {
    Self {
      state: Arc::clone(&self.state),
      spans: Arc::default(),
    }
  }

  /// Runs `work` as a profiler zone on this thread and records it as the span `name`. Spans of parallel work may
  /// overlap.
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

  /// Takes the spans closed so far in this handle's record, in start order.
  pub fn take_spans(&self) -> Vec<JobSpan> {
    self.spans.take()
  }

  /// Enters a scope counting items, reported until the returned value is dropped.
  pub fn enter(&self, id: impl Into<String>, total: Option<u64>) -> JobScope {
    JobState::enter(&self.state, id, total)
  }

  /// Enters a scope counting bytes, reported until the returned value is dropped.
  pub fn enter_bytes(&self, id: impl Into<String>, total: Option<u64>) -> JobScope {
    JobState::enter_with_unit(&self.state, id, total, ProgressUnit::Bytes)
  }

  /// Sets or clears the name of what the job is working on, shown from the next report.
  pub fn set_detail(&self, detail: Option<String>) {
    self.state.set_detail(detail);
  }

  /// Asks the job to stop at its next safe boundary.
  pub fn cancel(&self) {
    self.state.cancel();
  }

  /// Returns whether the job was asked to stop.
  pub fn is_cancelled(&self) -> bool {
    self.state.is_cancelled()
  }

  /// Returns [`XrfError::Cancelled`] when the job was asked to stop, for a loop that stops with `?`.
  pub fn check_cancelled(&self) -> XrfResult<()> {
    if self.is_cancelled() {
      return Err(XrfError::cancelled("job was cancelled"));
    }

    Ok(())
  }

  /// Returns the time since the run started.
  pub fn elapsed(&self) -> Duration {
    self.state.elapsed()
  }

  /// Reports the current progress if the interval has passed.
  pub fn report_if_due(&self) {
    self.state.report_if_due();
  }

  /// Returns the current snapshot, or `None` when no scope is entered.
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
  /// Creates an inert job.
  fn default() -> Self {
    Self::inert()
  }
}

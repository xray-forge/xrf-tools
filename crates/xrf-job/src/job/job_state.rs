use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::Duration;

use crate::job::{JobScope, ProgressThrottle, ScopeState};
use crate::progress::{JobProgress, NoopSink, ProgressScope, ProgressSink, ProgressUnit};

/// State shared by every thread of one job run.
pub(crate) struct JobState {
  sink: Arc<dyn ProgressSink>,
  /// False for an inert job, which skips the whole emission path.
  is_reporting: bool,
  /// Run clock and the claim on the next report.
  progress_throttle: ProgressThrottle,
  /// Shared with every `without_progress` handle. Accessed relaxed, as nothing is published through it.
  cancelled: Arc<AtomicBool>,
  /// Active stack, outermost first; read only to build a snapshot.
  scopes: RwLock<Vec<Arc<ScopeState>>>,
  detail: RwLock<Option<String>>,
}

impl JobState {
  pub(crate) fn new(sink: Arc<dyn ProgressSink>, is_reporting: bool, interval: Duration) -> Self {
    Self {
      sink,
      is_reporting,
      progress_throttle: ProgressThrottle::new(interval),
      cancelled: Arc::new(AtomicBool::new(false)),
      scopes: RwLock::new(Vec::new()),
      detail: RwLock::new(None),
    }
  }

  /// Creates a state that reports nowhere, with its own stack and this run's cancellation and clock.
  pub(crate) fn without_progress(&self) -> Self {
    Self {
      sink: Arc::new(NoopSink),
      is_reporting: false,
      progress_throttle: self.progress_throttle.sharing_clock(),
      cancelled: Arc::clone(&self.cancelled),
      scopes: RwLock::new(Vec::new()),
      detail: RwLock::new(None),
    }
  }

  pub(crate) fn enter(state: &Arc<Self>, id: impl Into<String>, total: Option<u64>) -> JobScope {
    Self::enter_with_unit(state, id, total, ProgressUnit::Items)
  }

  pub(crate) fn enter_with_unit(
    state: &Arc<Self>,
    id: impl Into<String>,
    total: Option<u64>,
    unit: ProgressUnit,
  ) -> JobScope {
    let scope: Arc<ScopeState> = Arc::new(ScopeState::new(id.into(), unit, total));

    state.write_scopes().push(Arc::clone(&scope));

    // Never throttled, since a missed phase change would leave the wrong phase on screen until the next one.
    state.emit();

    JobScope::new(Arc::clone(state), scope)
  }

  /// Leaves a scope and reports the one it was inside.
  pub(crate) fn leave(&self, scope: &Arc<ScopeState>) {
    let mut scopes: RwLockWriteGuard<'_, Vec<Arc<ScopeState>>> = self.write_scopes();

    // Removed by identity, since a caller may drop scopes out of order.
    if let Some(index) = scopes.iter().position(|entered| Arc::ptr_eq(entered, scope)) {
      scopes.remove(index);
    }

    let is_inside_another: bool = !scopes.is_empty();

    drop(scopes);

    if is_inside_another {
      self.emit();
    }
  }

  pub(crate) fn set_detail(&self, detail: Option<String>) {
    *self.detail.write().unwrap_or_else(PoisonError::into_inner) = detail;
  }

  pub(crate) fn cancel(&self) {
    self.cancelled.store(true, Ordering::Relaxed);
  }

  pub(crate) fn is_cancelled(&self) -> bool {
    self.cancelled.load(Ordering::Relaxed)
  }

  pub(crate) fn elapsed(&self) -> Duration {
    self.progress_throttle.elapsed()
  }

  /// Reports when the interval has passed and this thread claims the report.
  pub(crate) fn report_if_due(&self) {
    if !self.is_reporting {
      return;
    }

    if self.progress_throttle.is_immediate() || self.progress_throttle.claim() {
      self.report();
    }
  }

  /// Reports now, regardless of the interval.
  pub(crate) fn emit(&self) {
    if !self.is_reporting {
      return;
    }

    self.progress_throttle.stamp();
    self.report();
  }

  fn report(&self) {
    let progress: JobProgress = self.describe();

    // An empty stack means the job is between scopes or finished, so there is no phase to report.
    if progress.scopes.is_empty() {
      return;
    }

    self.sink.report(&progress);
  }

  pub(crate) fn describe(&self) -> JobProgress {
    JobProgress {
      scopes: self
        .read_scopes()
        .iter()
        .map(|scope| scope.describe())
        .collect::<Vec<ProgressScope>>(),
      duration: self.progress_throttle.elapsed(),
      detail: self.detail.read().unwrap_or_else(PoisonError::into_inner).clone(),
    }
  }

  /// Locks the stack for reading, ignoring poisoning so a panicked job still shows how far it got.
  fn read_scopes(&self) -> RwLockReadGuard<'_, Vec<Arc<ScopeState>>> {
    self.scopes.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_scopes(&self) -> RwLockWriteGuard<'_, Vec<Arc<ScopeState>>> {
    self.scopes.write().unwrap_or_else(PoisonError::into_inner)
  }
}

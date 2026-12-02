use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::Duration;

use crate::job::{JobScope, LevelState, ProgressThrottle};
use crate::progress::{JobProgress, NoopSink, ProgressLevel, ProgressSink, ProgressUnit};

/// Everything one job run shares, however many threads are doing its work.
pub(crate) struct JobState {
  sink: Arc<dyn ProgressSink>,
  /// False for an inert job, which skips the whole emission path rather than reporting into a sink that discards.
  is_reporting: bool,
  /// When the run started, and which thread may report right now.
  progress_throttle: ProgressThrottle,
  /// Relaxed, because nothing is published through this flag: the operation reads it, decides to stop, and reports what
  /// it had already finished through its own return value. Shared with every handle made by `without_progress`.
  cancelled: Arc<AtomicBool>,
  /// The active stack, outermost first. Written on enter and leave, read only when a snapshot is actually being built.
  levels: RwLock<Vec<Arc<LevelState>>>,
  detail: RwLock<Option<String>>,
}

impl JobState {
  pub(crate) fn new(sink: Arc<dyn ProgressSink>, is_reporting: bool, interval: Duration) -> Self {
    Self {
      sink,
      is_reporting,
      progress_throttle: ProgressThrottle::new(interval),
      cancelled: Arc::new(AtomicBool::new(false)),
      levels: RwLock::new(Vec::new()),
      detail: RwLock::new(None),
    }
  }

  /// The same run, cancelled and timed with this one, with a stack of its own that reports nowhere.
  pub(crate) fn without_progress(&self) -> Self {
    Self {
      sink: Arc::new(NoopSink),
      is_reporting: false,
      progress_throttle: self.progress_throttle.sharing_clock(),
      cancelled: Arc::clone(&self.cancelled),
      levels: RwLock::new(Vec::new()),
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
    let level: Arc<LevelState> = Arc::new(LevelState::new(id.into(), unit, total));

    state.write_levels().push(Arc::clone(&level));

    // A phase change is the highest-value thing a job says, so it is never left to the throttle. A reader that missed
    // one would show the wrong phase for as long as the next one lasts.
    state.emit();

    JobScope::new(Arc::clone(state), level)
  }

  /// Leave a level, showing whatever now sits below it.
  pub(crate) fn leave(&self, level: &Arc<LevelState>) {
    let mut levels: RwLockWriteGuard<'_, Vec<Arc<LevelState>>> = self.write_levels();

    // By identity rather than by position: scopes are dropped in the order they were entered, but a caller holding one
    // longer than the code around it suggests must remove its own level rather than somebody else's.
    if let Some(index) = levels.iter().position(|entered| Arc::ptr_eq(entered, level)) {
      levels.remove(index);
    }

    let is_inside_another: bool = !levels.is_empty();

    drop(levels);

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

  /// One unit was counted somewhere; report it where the throttle says this thread is the one to.
  pub(crate) fn report_if_due(&self) {
    if !self.is_reporting {
      return;
    }

    if self.progress_throttle.is_immediate() || self.progress_throttle.claim() {
      self.report();
    }
  }

  /// Emit now, regardless of the interval.
  pub(crate) fn emit(&self) {
    if !self.is_reporting {
      return;
    }

    self.progress_throttle.stamp();
    self.report();
  }

  fn report(&self) {
    let progress: JobProgress = self.describe();

    // An empty stack is a job between levels or already finished, and describing it would report a run with no phase
    // as though it had one.
    if progress.levels.is_empty() {
      return;
    }

    self.sink.report(&progress);
  }

  pub(crate) fn describe(&self) -> JobProgress {
    JobProgress {
      levels: self
        .read_levels()
        .iter()
        .map(|level| level.describe())
        .collect::<Vec<ProgressLevel>>(),
      duration: self.progress_throttle.elapsed(),
      detail: self.detail.read().unwrap_or_else(PoisonError::into_inner).clone(),
    }
  }

  /// A panicking sink or a panicking operation leaves the stack readable rather than poisoning every later snapshot:
  /// what a job had reached when it fell over is exactly what a reader is trying to find out.
  fn read_levels(&self) -> RwLockReadGuard<'_, Vec<Arc<LevelState>>> {
    self.levels.read().unwrap_or_else(PoisonError::into_inner)
  }

  fn write_levels(&self) -> RwLockWriteGuard<'_, Vec<Arc<LevelState>>> {
    self.levels.write().unwrap_or_else(PoisonError::into_inner)
  }
}

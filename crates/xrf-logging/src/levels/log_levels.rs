use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use env_filter::Filter;
use log::{Level, LevelFilter, Metadata, Record};
use xrf_error::{XrfError, XrfResult};

use crate::levels::log_level_change::LogLevelChange;
use crate::levels::log_levels_seen::LogLevelsSeen;
use crate::levels::log_levels_state::LogLevelsState;
use crate::log_filter::LogFilter;

/// Process-wide filter generation counter, so a thread's cached filter never matches another instance's.
static GENERATIONS: AtomicU64 = AtomicU64::new(0);

thread_local! {
  /// Filter this thread last used, with its generation.
  static SEEN: RefCell<Option<LogLevelsSeen>> = const { RefCell::new(None) };
}

/// Levels the process logger accepts: the start rules (`RUST_LOG` or the build default) plus levels set at runtime.
/// After a change each thread re-reads the filter once under the lock, so a record costs one atomic read.
#[derive(Debug)]
pub struct LogLevels {
  rules: LogFilter,
  start: Filter,
  /// Generation of the filter in `state`; 0 until a level is set.
  generation: AtomicU64,
  state: Mutex<LogLevelsState>,
  /// Whether the process logger uses these levels, so changes also update `log`'s max level.
  is_installed: AtomicBool,
}

impl LogLevels {
  /// Maximum standing changes; each adds a directive every record is checked against.
  pub const MOST_CHANGES: usize = 64;

  /// Creates levels starting from `rules` with no changes.
  pub fn new(rules: LogFilter) -> Self {
    let start: Filter = rules.build_filter();

    Self {
      state: Mutex::new(LogLevelsState {
        changes: Vec::new(),
        filter: Arc::new(start.clone()),
        generation: 0,
      }),
      rules,
      start,
      generation: AtomicU64::new(0),
      is_installed: AtomicBool::new(false),
    }
  }

  /// Returns the start rules.
  pub fn get_rules(&self) -> &LogFilter {
    &self.rules
  }

  /// Returns the standing changes in the order made.
  pub fn list_changes(&self) -> Vec<LogLevelChange> {
    self.lock().changes.clone()
  }

  /// Returns the lowest level `target` currently passes at; `Off` when none.
  pub fn find_level(&self, target: &str) -> LevelFilter {
    Level::iter()
      .filter(|level| self.enabled(&Metadata::builder().target(target).level(*level).build()))
      .last()
      .map_or(LevelFilter::Off, |level| level.to_level_filter())
  }

  /// Sets `level` for targets starting with `target`, or all targets when `None`; a `None` level removes the change.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::MOST_CHANGES`] already stand and `target` is not one of them.
  pub fn set(&self, target: Option<&str>, level: Option<LevelFilter>) -> XrfResult<()> {
    let mut state: MutexGuard<'_, LogLevelsState> = self.lock();

    state.changes.retain(|change| change.target.as_deref() != target);

    if let Some(level) = level {
      if state.changes.len() >= Self::MOST_CHANGES {
        return Err(XrfError::invalid(format!(
          "{} levels are set already: take one back first",
          Self::MOST_CHANGES
        )));
      }

      state.changes.push(LogLevelChange {
        target: target.map(String::from),
        level,
      });
    }

    let filter: Filter = self.rules.build_filter_with(&state.changes);
    let most: LevelFilter = filter.filter();
    let generation: u64 = GENERATIONS.fetch_add(1, Ordering::Relaxed) + 1;

    state.filter = Arc::new(filter);
    state.generation = generation;
    self.generation.store(generation, Ordering::Release);

    if self.is_installed.load(Ordering::Relaxed) {
      log::set_max_level(most);
    }

    Ok(())
  }

  /// Marks these levels as the process logger's and raises `log`'s max level to the most verbose they accept.
  pub(crate) fn install(&self) {
    let state: MutexGuard<'_, LogLevelsState> = self.lock();

    self.is_installed.store(true, Ordering::Relaxed);
    log::set_max_level(state.filter.filter());
  }

  /// Returns whether a record with `metadata` passes.
  pub(crate) fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    self.decide(|filter| filter.enabled(metadata))
  }

  /// Returns whether `record` passes, including its message filter.
  pub(crate) fn matches(&self, record: &Record<'_>) -> bool {
    self.decide(|filter| filter.matches(record))
  }

  /// Decides with the current filter: the start filter until a level is set, then the filter this thread cached,
  /// re-read under the lock when its generation changed. Threads that cannot cache, such as exiting ones, always take
  /// the lock.
  fn decide(&self, by: impl Fn(&Filter) -> bool) -> bool {
    let generation: u64 = self.generation.load(Ordering::Acquire);

    if generation == 0 {
      return by(&self.start);
    }

    let kept: Option<bool> = SEEN
      .try_with(|seen| {
        let mut seen = seen.try_borrow_mut().ok()?;

        if seen.as_ref().is_none_or(|seen| seen.generation != generation) {
          let state: MutexGuard<'_, LogLevelsState> = self.lock();

          *seen = Some(LogLevelsSeen {
            generation: state.generation,
            filter: Arc::clone(&state.filter),
          });
        }

        seen.as_ref().map(|seen| by(&seen.filter))
      })
      .ok()
      .flatten();

    kept.unwrap_or_else(|| {
      // The lock is released before deciding, because formatting a message can log and come back here.
      let filter: Arc<Filter> = Arc::clone(&self.lock().filter);

      by(&filter)
    })
  }

  fn lock(&self) -> MutexGuard<'_, LogLevelsState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

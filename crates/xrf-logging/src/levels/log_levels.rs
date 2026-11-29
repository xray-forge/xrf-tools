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

/// Every filter any `LogLevels` made, counted across the process, so a generation names one filter of one instance and
/// a thread's kept filter can never be taken for another instance's.
static GENERATIONS: AtomicU64 = AtomicU64::new(0);

thread_local! {
  /// The filter this thread last decided a record by, with its generation.
  static SEEN: RefCell<Option<LogLevelsSeen>> = const { RefCell::new(None) };
}

/// Which records the process's logger takes: the rules it started with (`RUST_LOG`, else the build's default), and the
/// levels set over them while it runs, for every target or for the targets a name starts.
///
/// Until a level is set, a record is decided by the start's filter alone, as before anything could change. Once one
/// is, each record costs one atomic read beside the filter: each logging thread keeps the filter it last read with its
/// generation and takes the new one under the lock only once after a change, so no record waits on a lock.
#[derive(Debug)]
pub struct LogLevels {
  rules: LogFilter,
  start: Filter,
  /// The generation of the filter in `state`, none (0) until a level is set.
  generation: AtomicU64,
  state: Mutex<LogLevelsState>,
  /// Whether the process's logger decides by these levels, so a change also moves the level `log` lets through first.
  is_installed: AtomicBool,
}

impl LogLevels {
  /// How many changes may stand at once: a person sets a few; more is a script gone wrong, and each costs every record
  /// a directive.
  pub const MOST_CHANGES: usize = 64;

  /// The levels of a logger starting with `rules`, nothing set over them.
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

  /// The rules the logger started with.
  pub fn get_rules(&self) -> &LogFilter {
    &self.rules
  }

  /// The changes standing, in the order they were made.
  pub fn list_changes(&self) -> Vec<LogLevelChange> {
    self.lock().changes.clone()
  }

  /// The lowest level a record of `target` passes at now, `Off` where none does.
  pub fn find_level(&self, target: &str) -> LevelFilter {
    Level::iter()
      .filter(|level| self.enabled(&Metadata::builder().target(target).level(*level).build()))
      .last()
      .map_or(LevelFilter::Off, |level| level.to_level_filter())
  }

  /// Lets records of every target whose name starts with `target`, or of every target where it is none, through at
  /// `level` or above from now; `level` none takes that change back, leaving the start's rule for them.
  ///
  /// # Errors
  ///
  /// Returns that [`Self::MOST_CHANGES`] stand already where `target` is not one of them.
  pub fn set(&self, target: Option<&str>, level: Option<LevelFilter>) -> XrfResult<()> {
    let mut state: MutexGuard<'_, LogLevelsState> = self.lock();

    state.changes.retain(|change| change.target.as_deref() != target);

    if let Some(level) = level {
      if state.changes.len() >= Self::MOST_CHANGES {
        return Err(XrfError::new_invalid_error(format!(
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

  /// Marks these levels as the process logger's and lets `log` pass records up to the most verbose level they take.
  pub(crate) fn install(&self) {
    let state: MutexGuard<'_, LogLevelsState> = self.lock();

    self.is_installed.store(true, Ordering::Relaxed);
    log::set_max_level(state.filter.filter());
  }

  /// Whether a record described by `metadata` passes.
  pub(crate) fn enabled(&self, metadata: &Metadata<'_>) -> bool {
    self.decide(|filter| filter.enabled(metadata))
  }

  /// Whether `record` passes, its message filter included.
  pub(crate) fn matches(&self, record: &Record<'_>) -> bool {
    self.decide(|filter| filter.matches(record))
  }

  /// Decides by the filter standing: the start's until a level is set, else the one this thread kept while its
  /// generation still stands, else the new one taken under the lock and kept. A thread that cannot keep one, as it
  /// exits or as a record's message logs another record while it is decided, takes the standing one from the lock.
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
      // Let go before deciding, as a message that logs comes back here.
      let filter: Arc<Filter> = Arc::clone(&self.lock().filter);

      by(&filter)
    })
  }

  fn lock(&self) -> MutexGuard<'_, LogLevelsState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

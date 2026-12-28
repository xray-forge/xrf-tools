use std::sync::{Mutex, PoisonError, TryLockError};

use xrf_logging::ProcessStart;

use crate::run::game_run_info::GameRunInfo;
use crate::run::game_run_report::GameRunReport;
use crate::run::game_run_state::GameRunState;

/// Context of a run: the facts fixed at its start and the state it last stood in.
///
/// Play keeps the state on the main thread. Any thread may report it, a crashing one too.
#[derive(Debug)]
pub struct GameRunContext {
  info: GameRunInfo,
  state: Mutex<GameRunState>,
}

impl GameRunContext {
  /// Creates the context of the run `info` tells of, with no state known yet.
  pub fn new(info: GameRunInfo) -> Self {
    Self {
      info,
      state: Mutex::default(),
    }
  }

  /// Returns the facts fixed at the run's start.
  pub fn get_info(&self) -> &GameRunInfo {
    &self.info
  }

  /// Notes whether the run's loads read and write the caches.
  pub fn note_caching(&self, is_caching: bool) {
    self.update(|state| state.is_caching = Some(is_caching));
  }

  /// Changes the state by `change`.
  pub(crate) fn update(&self, change: impl FnOnce(&mut GameRunState)) {
    // A panic mid-change leaves whole fields, each true at some moment.
    change(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner));
  }

  /// Creates the run's report as of now.
  ///
  /// It never waits, so a panic hook may call it: a state another thread is changing is reported as not read.
  pub fn create_report(&self) -> GameRunReport {
    let uptime = ProcessStart::get_uptime();

    match self.state.try_lock() {
      Ok(state) => GameRunReport::of(&self.info, Some(&state), uptime),
      Err(TryLockError::Poisoned(poisoned)) => GameRunReport::of(&self.info, Some(&poisoned.into_inner()), uptime),
      Err(TryLockError::WouldBlock) => GameRunReport::of(&self.info, None, uptime),
    }
  }
}

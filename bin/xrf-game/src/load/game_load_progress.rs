use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use xrf_game_state::{GameSessionReadObserver, GameSessionReadStage};
use xrf_logging::ProcessStart;

use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_stage_state::GameLoadStageState;

/// Load progress by stage, shared across threads with the loading view. Stages begin, may report a fraction, and end,
/// each an equal share as in X-Ray's loading screen; each stage's time is logged when it ends.
#[derive(Debug)]
pub(crate) struct GameLoadProgress {
  stages: Mutex<Vec<GameLoadStageState>>,
}

impl GameLoadProgress {
  /// Creates progress for `stages`, none begun.
  pub(crate) fn new(stages: &[GameLoadStage]) -> Self {
    Self {
      stages: Mutex::new(
        stages
          .iter()
          .map(|stage| GameLoadStageState {
            stage: *stage,
            began: None,
            ended: None,
            fraction: 0.0,
          })
          .collect(),
      ),
    }
  }

  /// Runs `work` as `stage`, beginning and ending it around the call.
  pub(crate) fn run<T>(&self, stage: GameLoadStage, work: impl FnOnce() -> T) -> T {
    self.begin(stage);

    let done: T = work();

    self.finish(stage);

    done
  }

  /// Begins `stage`; ignored when repeated or not part of the load.
  pub(crate) fn begin(&self, stage: GameLoadStage) {
    if let Some(state) = self.lock().iter_mut().find(|state| state.stage == stage)
      && state.began.is_none()
    {
      state.began = Some(Instant::now());
    }
  }

  /// Sets `stage` to `fraction` from 0 to 1, beginning it if needed.
  pub(crate) fn advance(&self, stage: GameLoadStage, fraction: f32) {
    self.begin(stage);

    if let Some(state) = self.lock().iter_mut().find(|state| state.stage == stage) {
      state.fraction = fraction;
    }
  }

  /// Ends `stage` and logs its time; ignored when repeated or not part of the load.
  pub(crate) fn finish(&self, stage: GameLoadStage) {
    let mut stages: MutexGuard<'_, Vec<GameLoadStageState>> = self.lock();
    let Some(state) = stages.iter_mut().find(|state| state.stage == stage) else {
      return;
    };

    if state.ended.is_some() {
      return;
    }

    let now: Instant = Instant::now();
    let began: Instant = *state.began.get_or_insert(now);

    state.ended = Some(now);
    log::info!(
      "Loading: {} took {:.1?}, done {:.1?} after launch",
      stage.get_title(),
      now.duration_since(began),
      ProcessStart::get_uptime()
    );
  }

  /// Returns whether every stage ended.
  pub(crate) fn is_done(&self) -> bool {
    self.lock().iter().all(|state| state.ended.is_some())
  }

  /// Returns overall progress from 0 to 1, each stage an equal share and running ones by fraction.
  pub(crate) fn get_progress(&self) -> f32 {
    let stages: MutexGuard<'_, Vec<GameLoadStageState>> = self.lock();

    if stages.is_empty() {
      return 1.0;
    }

    stages.iter().map(GameLoadStageState::get_share).sum::<f32>() / stages.len() as f32
  }

  /// Lists running stages in load order.
  pub(crate) fn list_running(&self) -> Vec<GameLoadStage> {
    self
      .lock()
      .iter()
      .filter(|state| state.is_running())
      .map(|state| state.stage)
      .collect()
  }

  fn lock(&self) -> MutexGuard<'_, Vec<GameLoadStageState>> {
    self.stages.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

/// Shows the simulation's opening as the load's own stages: its start as the new game's, its level as the level's, its
/// physics as the collision's.
impl GameSessionReadObserver for GameLoadProgress {
  fn begin(&self, stage: GameSessionReadStage) {
    Self::begin(self, GameLoadStage::from(stage));
  }

  fn finish(&self, stage: GameSessionReadStage) {
    Self::finish(self, GameLoadStage::from(stage));
  }
}

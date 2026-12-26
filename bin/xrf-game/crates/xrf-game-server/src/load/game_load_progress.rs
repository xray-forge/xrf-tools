use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::OrderedMap;

use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_stage_state::GameLoadStageState;
use crate::session::read::game_session_read_observer::GameSessionReadObserver;
use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// Progress of a load by stage, shared between its threads and its view. Every stage is an equal share, as in X-Ray's
/// loading screen, and its time is logged when it ends.
#[derive(Debug)]
pub struct GameLoadProgress {
  /// Stages of the load in start order.
  stages: Mutex<OrderedMap<GameLoadStage, GameLoadStageState>>,
}

impl GameLoadProgress {
  /// Creates progress for `stages`, none begun.
  pub fn new(stages: &[GameLoadStage]) -> Self {
    Self {
      stages: Mutex::new(
        stages
          .iter()
          .map(|stage| (*stage, GameLoadStageState::default()))
          .collect(),
      ),
    }
  }

  /// Runs `work` as `stage`, which begins before the call and ends after it.
  pub(crate) fn run<T>(&self, stage: GameLoadStage, work: impl FnOnce() -> T) -> T {
    self.begin(stage);

    let done: T = work();

    self.finish(stage);

    done
  }

  /// Begins `stage`; ignored when already begun or not part of the load.
  pub(crate) fn begin(&self, stage: GameLoadStage) {
    if let Some(state) = self.lock().get_mut(&stage) {
      state.begin();
    }
  }

  /// Ends `stage` and logs its time; ignored when already ended or not part of the load.
  pub(crate) fn finish(&self, stage: GameLoadStage) {
    if let Some(state) = self.lock().get_mut(&stage) {
      state.finish(stage.get_title());
    }
  }

  /// Returns whether every stage has ended.
  pub fn is_done(&self) -> bool {
    self.lock().values().all(GameLoadStageState::is_ended)
  }

  /// Lists each stage's share of the load in load order: 1 once ended, else 0.
  pub fn list_shares(&self) -> Vec<f32> {
    self.lock().values().map(GameLoadStageState::get_share).collect()
  }

  /// Lists the running stages in load order.
  pub fn list_running(&self) -> Vec<GameLoadStage> {
    self
      .lock()
      .iter()
      .filter(|(_, state)| state.is_running())
      .map(|(stage, _)| *stage)
      .collect()
  }

  fn lock(&self) -> MutexGuard<'_, OrderedMap<GameLoadStage, GameLoadStageState>> {
    self.stages.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

/// Reports the stages of a session's read as the load's own stages.
impl GameSessionReadObserver for GameLoadProgress {
  fn begin(&self, stage: GameSessionReadStage) {
    Self::begin(self, GameLoadStage::from(stage));
  }

  fn finish(&self, stage: GameSessionReadStage) {
    Self::finish(self, GameLoadStage::from(stage));
  }
}

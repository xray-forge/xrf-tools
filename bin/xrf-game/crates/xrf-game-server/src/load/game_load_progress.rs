use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::OrderedMap;

use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_load_stage_state::GameLoadStageState;
use crate::session::read::game_session_read_observer::GameSessionReadObserver;
use crate::session::read::game_session_read_stage::GameSessionReadStage;

/// The simulation's load progress by stage, shared between the load's threads and whoever shows it. Stages begin and
/// end, each an equal share as in X-Ray's loading screen; each stage's time is logged when it ends.
#[derive(Debug)]
pub struct GameLoadProgress {
  /// Each stage of the load in start order.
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

  /// Runs `work` as `stage`, beginning and ending it around the call.
  pub(crate) fn run<T>(&self, stage: GameLoadStage, work: impl FnOnce() -> T) -> T {
    self.begin(stage);

    let done: T = work();

    self.finish(stage);

    done
  }

  /// Begins `stage`; ignored when repeated or not part of the load.
  pub(crate) fn begin(&self, stage: GameLoadStage) {
    if let Some(state) = self.lock().get_mut(&stage) {
      state.begin();
    }
  }

  /// Ends `stage` and logs its time; ignored when repeated or not part of the load.
  pub(crate) fn finish(&self, stage: GameLoadStage) {
    if let Some(state) = self.lock().get_mut(&stage) {
      state.finish(stage.get_title());
    }
  }

  /// Returns whether every stage ended.
  pub fn is_done(&self) -> bool {
    self.lock().values().all(GameLoadStageState::is_ended)
  }

  /// Lists each stage's share of the load from 0 to 1 in load order: 1 once ended, 0 before.
  pub fn list_shares(&self) -> Vec<f32> {
    self.lock().values().map(GameLoadStageState::get_share).collect()
  }

  /// Lists running stages in load order.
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

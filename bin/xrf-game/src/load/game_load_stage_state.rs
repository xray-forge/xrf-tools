use std::time::Instant;

use crate::load::game_load_stage::GameLoadStage;

/// Load stage state: begin and end times and an optional fraction from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameLoadStageState {
  pub(crate) stage: GameLoadStage,
  pub(crate) began: Option<Instant>,
  pub(crate) ended: Option<Instant>,
  pub(crate) fraction: f32,
}

impl GameLoadStageState {
  /// Returns its share of the load: 1 once ended, its fraction while running, 0 before.
  pub(crate) fn get_share(&self) -> f32 {
    if self.ended.is_some() {
      1.0
    } else if self.began.is_some() {
      self.fraction.clamp(0.0, 1.0)
    } else {
      0.0
    }
  }

  pub(crate) fn is_running(&self) -> bool {
    self.began.is_some() && self.ended.is_none()
  }
}

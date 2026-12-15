use std::sync::mpsc::Sender;

use xrf_game_save::SaveName;

use crate::save::game_save_answer::GameSaveAnswer;

/// Ask to save the running game as `name`, or as the next quick save with none, answered once written or refused.
#[derive(Debug)]
pub(crate) struct GameSaveAsk {
  pub(crate) name: Option<SaveName>,
  pub(crate) reply: Sender<GameSaveAnswer>,
}

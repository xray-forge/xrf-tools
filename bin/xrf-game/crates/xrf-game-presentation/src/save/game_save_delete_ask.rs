use std::sync::mpsc::Sender;

use xrf_game_save::SaveName;

use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;

/// Ask to delete save `name` and its backup, answered once deleted or refused.
#[derive(Debug)]
pub(crate) struct GameSaveDeleteAsk {
  pub(crate) name: SaveName,
  pub(crate) reply: Sender<GameSaveDeleteAnswer>,
}

use std::sync::mpsc::Sender;

use xrf_game_save::SaveRead;

use crate::save::game_load_answer::GameLoadAnswer;

/// A save a load read, waiting to be put in place of the game played or opened from its spawn: the name it is shown
/// by, what was read, and the load's asker, answered once that is done.
#[derive(Debug)]
pub(crate) struct GameSaveRead {
  pub(crate) name: String,
  pub(crate) read: SaveRead,
  pub(crate) reply: Sender<GameLoadAnswer>,
}

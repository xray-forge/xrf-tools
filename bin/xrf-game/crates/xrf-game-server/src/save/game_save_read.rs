use std::sync::mpsc::Sender;

use xrf_game_save::SaveRead;

use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_save_loading::GameSaveLoading;

/// Save read from the store, waiting for the server to restore or open it, with the channel its load is answered on.
#[derive(Debug)]
pub(crate) struct GameSaveRead {
  pub(crate) name: String,
  pub(crate) read: SaveRead,
  pub(crate) reply: Sender<GameLoadAnswer>,
  /// Refuses a save until the load begins.
  pub(crate) loading: GameSaveLoading,
}

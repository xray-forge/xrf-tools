use std::sync::mpsc::Sender;

use xrf_game_save::SaveName;

use crate::save::game_load_answer::GameLoadAnswer;

/// Ask to load save `name`, or the newest quick save with none, answered once loaded or refused.
#[derive(Debug)]
pub(crate) struct GameLoadAsk {
  pub(crate) name: Option<SaveName>,
  pub(crate) reply: Sender<GameLoadAnswer>,
}

use std::sync::mpsc::{Receiver, Sender};

use xrf_error::XrfResult;
use xrf_game_server::{GameLoadAnswer, GameSaveRestored};

/// A save the loop puts in place between ticks, answering its load's asker once done; play settles it each frame.
#[derive(Debug)]
pub(crate) struct GameLoadFlight {
  pub(crate) reply: Sender<GameLoadAnswer>,
  pub(crate) restored: Receiver<XrfResult<GameSaveRestored>>,
}

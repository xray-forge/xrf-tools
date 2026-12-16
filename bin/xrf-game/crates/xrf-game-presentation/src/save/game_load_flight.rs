use std::sync::mpsc::{Receiver, Sender};

use xrf_error::XrfResult;
use xrf_game_server::GameLoadAnswer;

use crate::save::game_save_read_answer::GameSaveReadAnswer;
use crate::save::game_save_restored::GameSaveRestored;

/// A load on its way: its save read off the main thread, then put in place by the loop between ticks; each answers its
/// asker once done.
#[derive(Debug)]
pub(crate) enum GameLoadFlight {
  Reading {
    reply: Sender<GameLoadAnswer>,
    read: Receiver<GameSaveReadAnswer>,
  },
  Restoring {
    reply: Sender<GameLoadAnswer>,
    restored: Receiver<XrfResult<GameSaveRestored>>,
  },
}

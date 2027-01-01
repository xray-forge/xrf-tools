use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use xrf_error::XrfResult;

use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_parts::GameLoadParts;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_save_restored::GameSaveRestored;

/// Save the running game's loop restores between ticks, even while held, with the channel its load is answered on.
pub(crate) struct GameRestore {
  reply: Sender<GameLoadAnswer>,
  /// Answer of the loop, sent once it published the restored frame.
  restored: Receiver<XrfResult<GameSaveRestored>>,
}

impl GameRestore {
  /// Answer to a load whose game stopped first.
  pub(crate) const STOPPED: &'static str = "the game stopped before the save was loaded";

  /// Requests the loop of `simulation` to restore the save `read`.
  pub(crate) fn start(simulation: &GameSimulation, read: GameSaveRead) -> Self {
    let GameSaveRead {
      name,
      read,
      reply,
      loading,
    } = read;

    drop(loading);

    Self {
      reply,
      restored: simulation.restore_saved(name, read),
    }
  }

  /// Checks for the loop's answer and sends it to the load's caller; a restored save is also added to `notices`.
  /// Returns `None` until the loop answers, else the result.
  pub(crate) fn advance<P: GameLoadParts>(&self, notices: &mut Vec<GameServerNotice<P>>) -> Option<Result<(), String>> {
    let restored: Result<GameSaveRestored, String> = match self.restored.try_recv() {
      Ok(restored) => restored.map_err(|error| error.to_string()),
      Err(TryRecvError::Empty) => return None,
      Err(TryRecvError::Disconnected) => Err(String::from(Self::STOPPED)),
    };

    match restored {
      Ok(GameSaveRestored { loaded, heading }) => {
        notices.push(GameServerNotice::Restored(heading));
        self.answer(Ok(GameLoadOutcome::Loaded(loaded)));

        Some(Ok(()))
      }
      Err(failure) => {
        self.answer(Err(failure.clone()));

        Some(Err(failure))
      }
    }
  }

  /// Answers a load whose game stopped before the loop restored the save.
  pub(crate) fn abandon(self) {
    self.answer(Err(String::from(Self::STOPPED)));
  }

  fn answer(&self, answer: GameLoadAnswer) {
    // The caller may have stopped waiting.
    let _ = self.reply.send(answer);
  }
}

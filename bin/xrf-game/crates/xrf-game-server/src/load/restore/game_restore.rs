use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use xrf_error::XrfResult;

use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_parts::GameLoadParts;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_save_restored::GameSaveRestored;

/// A save the running game's loop puts in place of its state between ticks, held or not, and the load's asker,
/// answered once done.
pub(crate) struct GameRestore {
  reply: Sender<GameLoadAnswer>,
  /// The loop's answer, sent once it published the restored game's frame.
  restored: Receiver<XrfResult<GameSaveRestored>>,
}

impl GameRestore {
  /// Why a load is answered unloaded when its game stopped first.
  const STOPPED: &'static str = "the game stopped before the save was loaded";

  /// Asks the loop of `simulation` to put the save `read` in place.
  pub(crate) fn start(simulation: &GameSimulation, read: GameSaveRead) -> Self {
    let GameSaveRead { name, read, reply } = read;

    Self {
      reply,
      restored: simulation.restore_saved(name, read),
    }
  }

  /// Follows the restore in `simulation`: a save put in place is told in `notices` and answered to its asker, the
  /// levels its game entered taken as passed, so its own level is not followed as a change; one the loop refused is
  /// answered why. Returns `None` until the loop answers, else whether the save is in place or why not.
  pub(crate) fn advance<P: GameLoadParts>(
    &self,
    simulation: &mut GameSimulation,
    notices: &mut Vec<GameServerNotice<P>>,
  ) -> Option<Result<(), String>> {
    let restored: Result<GameSaveRestored, String> = match self.restored.try_recv() {
      Ok(restored) => restored.map_err(|error| error.to_string()),
      Err(TryRecvError::Empty) => return None,
      Err(TryRecvError::Disconnected) => Err(String::from(Self::STOPPED)),
    };

    match restored {
      Ok(GameSaveRestored {
        loaded,
        heading,
        entered,
      }) => {
        simulation.pass_level(entered);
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

  /// Answers the asker of a save whose game is stopped before the loop put it in place.
  pub(crate) fn abandon(self) {
    self.answer(Err(String::from(Self::STOPPED)));
  }

  fn answer(&self, answer: GameLoadAnswer) {
    // An asker that stopped waiting needs no answer.
    let _ = self.reply.send(answer);
  }
}

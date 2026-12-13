use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use xrf_game_save::{QuickSaves, SaveListing, SaveName, SaveRead, SaveStore};

use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_flight::GameLoadFlight;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_read_answer::GameSaveReadAnswer;
use crate::save::game_save_writing::GameSaveWriting;

/// Presentation's saves: the store they are written to, the one save being written, and the loads on their way, which
/// play settles each frame.
#[derive(Debug)]
pub(crate) struct GameSaves {
  /// Where saves are kept; `None` when the game has no directory of its own.
  store: Option<SaveStore>,
  is_writing: Arc<AtomicBool>,
  flights: Vec<GameLoadFlight>,
}

impl GameSaves {
  /// Why a save or load is refused when the game has no directory to keep saves in.
  pub(crate) const NO_STORE: &'static str = "the game has no directory of its own to keep saves in";

  /// Creates the saves kept in `directory`, none without one.
  pub(crate) fn new(directory: Option<std::path::PathBuf>) -> Self {
    Self {
      store: directory.map(SaveStore::new),
      is_writing: Arc::new(AtomicBool::new(false)),
      flights: Vec::new(),
    }
  }

  pub(crate) fn get_store(&self) -> Option<&SaveStore> {
    self.store.as_ref()
  }

  /// Writes `job` on a thread of its own, answering through `reply`; refused while another save is being written.
  pub(crate) fn write(&self, job: GameSaveJob, reply: Sender<GameSaveAnswer>) {
    let Some(writing) = GameSaveWriting::begin(&self.is_writing) else {
      let _ = reply.send(Err(String::from("another save is still being written")));

      return;
    };
    let spawned: io::Result<JoinHandle<()>> = thread::Builder::new().name(String::from("game save")).spawn(move || {
      let answer: GameSaveAnswer = job.run();

      drop(writing);

      if let Err(reason) = &answer {
        log::error!("The game was not saved: {reason}");
      }

      let _ = reply.send(answer);
    });

    if let Err(error) = spawned {
      log::error!("The save's thread did not start: {error}");
    }
  }

  /// Reads save `name`, or the newest quick save with none, on a thread of its own, keeping the load until play puts it
  /// in place.
  pub(crate) fn read(&mut self, name: Option<SaveName>, reply: Sender<GameLoadAnswer>) {
    let Some(store) = self.store.clone() else {
      let _ = reply.send(Err(String::from(Self::NO_STORE)));

      return;
    };
    let (sender, read): (Sender<GameSaveReadAnswer>, Receiver<GameSaveReadAnswer>) = mpsc::channel();
    let spawned: io::Result<JoinHandle<()>> = thread::Builder::new().name(String::from("game load")).spawn(move || {
      let _ = sender.send(Self::read_save(&store, name));
    });

    match spawned {
      Ok(_) => self.flights.push(GameLoadFlight::Reading { reply, read }),
      Err(error) => {
        let _ = reply.send(Err(format!("the load's thread did not start: {error}")));
      }
    }
  }

  /// Keeps `flight` until it lands.
  pub(crate) fn keep(&mut self, flight: GameLoadFlight) {
    self.flights.push(flight);
  }

  /// Takes the loads on their way, for play to settle and keep again those still flying.
  pub(crate) fn take_flights(&mut self) -> Vec<GameLoadFlight> {
    std::mem::take(&mut self.flights)
  }

  /// Reads save `name` of `store`, or its newest quick save with none.
  fn read_save(store: &SaveStore, name: Option<SaveName>) -> GameSaveReadAnswer {
    let name: SaveName = match name {
      Some(name) => name,
      None => {
        let quick: QuickSaves = QuickSaves::DEFAULT;
        let listings: Vec<SaveListing> = store
          .read_listings(&quick.get_names())
          .map_err(|error| format!("the quick saves did not list: {error}"))?;

        quick
          .find_newest(&listings)
          .ok_or_else(|| String::from("there is no quick save to load"))?
      }
    };
    let read: SaveRead = store
      .read(&name)
      .map_err(|error| format!("save '{}' did not read: {error}", name.as_str()))?;

    Ok((name, read))
  }
}

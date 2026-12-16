use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Instant;

use xrf_game_save::{SaveListing, SaveName, SaveRead, SaveStore};

use crate::console::game_server_game::GameServerGame;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_save_writing::GameSaveWriting;
use crate::save::game_saves_listed::GameSavesListed;

/// A run's saves: the store they are kept in, the one save being written, how many writes and deletions finished,
/// which a listing shown is told stale by, and the saves loads read, waiting for the server to put each in place or open
/// it (`take_reads`). Every file is read, written or deleted on a thread of its own.
#[derive(Debug)]
pub struct GameServerSaves {
  store: SaveStore,
  is_writing: Arc<AtomicBool>,
  revision: Arc<AtomicU64>,
  /// Given to each load's thread, which sends the save it read.
  read_sender: Sender<GameSaveRead>,
  reads: Receiver<GameSaveRead>,
}

impl GameServerSaves {
  /// Creates the saves kept in `directory`, made by the first save written.
  pub fn new(directory: PathBuf) -> Self {
    let (read_sender, reads): (Sender<GameSaveRead>, Receiver<GameSaveRead>) = mpsc::channel();

    Self {
      store: SaveStore::new(directory),
      is_writing: Arc::new(AtomicBool::new(false)),
      revision: Arc::new(AtomicU64::new(0)),
      read_sender,
      reads,
    }
  }

  /// Returns the store the saves are kept in.
  pub fn get_store(&self) -> &SaveStore {
    &self.store
  }

  /// Returns how many writes and deletions finished, written or not: a listing taken at another revision may be stale.
  pub fn get_revision(&self) -> u64 {
    self.revision.load(Ordering::Acquire)
  }

  /// Saves the running `game` as `name`, or as the next quick save with none, on a thread of its own, answered once
  /// written: the loop copies its state between ticks, `frame` makes the thumbnail there, and the thread encodes and
  /// writes. Refused while another save is being written, before the loop is asked anything or `frame` called.
  pub(crate) fn save(
    &self,
    game: GameServerGame<'_>,
    name: Option<SaveName>,
    frame: Option<GameSaveFrame>,
  ) -> Receiver<GameSaveAnswer> {
    let (reply, answer): (Sender<GameSaveAnswer>, Receiver<GameSaveAnswer>) = mpsc::channel();
    let Some(writing) = GameSaveWriting::begin(&self.is_writing) else {
      let _ = reply.send(Err(String::from("another save is still being written")));

      return answer;
    };
    let job: GameSaveJob = GameSaveJob {
      snapshot: game.game_loop.snapshot(GameSaveSnapshot::take),
      frame,
      context: Arc::clone(game.save_context),
      store: self.store.clone(),
      name,
      asked: Instant::now(),
    };
    let revision: Arc<AtomicU64> = Arc::clone(&self.revision);

    Self::spawn("game save", move || {
      let answer: GameSaveAnswer = job.run();

      drop(writing);
      revision.fetch_add(1, Ordering::AcqRel);

      if let Err(reason) = &answer {
        log::error!("The game was not saved: {reason}");
      }

      let _ = reply.send(answer);
    });

    answer
  }

  /// Reads the save named `name`, or the last save written with none, as X-Ray's `load_last_save`, on a thread of its
  /// own: a save read waits for the server (`take_reads`), one that did not read answers `reply` why.
  pub(crate) fn read(&self, name: Option<SaveName>, reply: Sender<GameLoadAnswer>) {
    let store: SaveStore = self.store.clone();
    let reads: Sender<GameSaveRead> = self.read_sender.clone();

    Self::spawn("game load", move || {
      match Self::read_save(&store, name.as_ref(), &reply) {
        Ok(read) => {
          let _ = reads.send(read);
        }
        Err(reason) => {
          let _ = reply.send(Err(reason));
        }
      }
    });
  }

  /// Takes the saves loads read since the last take, in the order they were read, for the server to put in place or
  /// open, answering each load's asker.
  pub(crate) fn take_reads(&self) -> Vec<GameSaveRead> {
    self.reads.try_iter().collect()
  }

  /// Lists every save, newest first, on a thread of its own, answering through `reply` with the entry `create` makes
  /// of each listing there: the listing itself for the console, with its thumbnail decoded for the saves window.
  pub fn list<T: Send + 'static>(
    &self,
    reply: Sender<GameSavesListed<T>>,
    create: impl Fn(SaveListing) -> T + Send + 'static,
  ) {
    let store: SaveStore = self.store.clone();

    Self::spawn("game saves list", move || {
      let listed: GameSavesListed<T> = store
        .list()
        .map(|listings: Vec<SaveListing>| listings.into_iter().map(&create).collect())
        .map_err(|error| format!("the saves did not list: {error}"));

      let _ = reply.send(listed);
    });
  }

  /// Deletes the save named `name` and its backup on a thread of its own, answering through `reply` with the name it
  /// was shown by.
  pub fn delete(&self, name: SaveName, reply: Sender<GameSaveDeleteAnswer>) {
    let store: SaveStore = self.store.clone();
    let revision: Arc<AtomicU64> = Arc::clone(&self.revision);

    Self::spawn("game save delete", move || {
      let deleted: GameSaveDeleteAnswer = Self::delete_save(&store, &name);

      revision.fetch_add(1, Ordering::AcqRel);

      let _ = reply.send(deleted);
    });
  }

  /// Runs `work` on a thread named `name`; one that did not start is logged, and its work is dropped with the reply it
  /// holds, so its asker's receiver ends unanswered.
  fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(error) = thread::Builder::new().name(name.to_owned()).spawn(work) {
      log::error!("The {name} thread did not start: {error}");
    }
  }

  /// Reads the save named `name` of `store`, or its last save written with none, kept with the name it is shown by
  /// and the load's `reply`.
  fn read_save(
    store: &SaveStore,
    name: Option<&SaveName>,
    reply: &Sender<GameLoadAnswer>,
  ) -> Result<GameSaveRead, String> {
    let listing: SaveListing = match name {
      Some(name) => store
        .find(name)
        .map_err(|error| format!("the saves did not list: {error}"))?
        .ok_or_else(|| format!("there is no save named '{name}'"))?,
      None => store
        .find_last()
        .map_err(|error| format!("the saves did not list: {error}"))?
        .ok_or_else(|| String::from("there is no save to load"))?,
    };
    let shown: String = listing.get_name().to_owned();
    let read: SaveRead = store
      .read(&listing.slot)
      .map_err(|error| format!("save '{shown}' did not read: {error}"))?;

    Ok(GameSaveRead {
      name: shown,
      read,
      reply: reply.clone(),
    })
  }

  /// Deletes the save named `name` of `store` and its backup, answering the name it was shown by.
  fn delete_save(store: &SaveStore, name: &SaveName) -> GameSaveDeleteAnswer {
    let listing: SaveListing = store
      .find(name)
      .map_err(|error| format!("the saves did not list: {error}"))?
      .ok_or_else(|| format!("there is no save named '{name}'"))?;
    let shown: String = listing.get_name().to_owned();

    store
      .delete(&listing.slot)
      .map_err(|error| format!("save '{shown}' did not delete: {error}"))?;

    Ok(shown)
  }
}

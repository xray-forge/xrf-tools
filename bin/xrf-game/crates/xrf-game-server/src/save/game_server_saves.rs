use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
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

/// Saves of the run. Each file is read, written or deleted on its own thread, and only one save is written at a time.
#[derive(Debug)]
pub struct GameServerSaves {
  store: SaveStore,
  is_writing: Arc<AtomicBool>,
  /// Thread of the last save, joined by [`Self::finish_writing`].
  writer: Mutex<Option<JoinHandle<()>>>,
  revision: Arc<AtomicU64>,
  /// Sender for the load threads, which send the saves they read.
  read_sender: Sender<GameSaveRead>,
  reads: Receiver<GameSaveRead>,
}

impl GameServerSaves {
  /// Creates the saves kept in `directory`, which the first save creates.
  pub fn new(directory: PathBuf) -> Self {
    let (read_sender, reads): (Sender<GameSaveRead>, Receiver<GameSaveRead>) = mpsc::channel();

    Self {
      store: SaveStore::new(directory),
      is_writing: Arc::new(AtomicBool::new(false)),
      writer: Mutex::new(None),
      revision: Arc::new(AtomicU64::new(0)),
      read_sender,
      reads,
    }
  }

  /// Returns the store the saves are kept in.
  pub fn get_store(&self) -> &SaveStore {
    &self.store
  }

  /// Returns the number of finished writes and deletions, successful or not. A listing taken at another revision may be
  /// stale.
  pub fn get_revision(&self) -> u64 {
    self.revision.load(Ordering::Acquire)
  }

  /// Returns whether a save is being written.
  pub fn is_writing(&self) -> bool {
    self.is_writing.load(Ordering::Acquire)
  }

  /// Waits until the save being written, if any, is on disk or has failed. The game's loop must still run, since the
  /// save waits for its snapshot.
  pub(crate) fn finish_writing(&self) {
    let writer: Option<JoinHandle<()>> = self.writer.lock().unwrap_or_else(PoisonError::into_inner).take();

    if let Some(writer) = writer
      && writer.join().is_err()
    {
      log::error!("The save's thread panicked");
    }
  }

  /// Saves the running `game` as `name`, or as the next quick save, and answers once written. The loop copies its state
  /// between ticks; a separate thread makes the thumbnail from `frame`, then encodes and writes. Refused at once while
  /// another save is being written.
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

    let writer: Option<JoinHandle<()>> = Self::spawn("game save", move || {
      let answer: GameSaveAnswer = job.run();

      drop(writing);
      revision.fetch_add(1, Ordering::AcqRel);

      if let Err(reason) = &answer {
        log::error!("The game was not saved: {reason}");
      }

      let _ = reply.send(answer);
    });

    *self.writer.lock().unwrap_or_else(PoisonError::into_inner) = writer;

    answer
  }

  /// Reads the save `name`, or the last one written, as X-Ray's `load_last_save`. The save read waits in `take_reads`,
  /// whose taker answers `reply`; a failed read answers `reply` with the reason.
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

  /// Takes the saves read since the last take, in order. The caller must restore or open each one and answer its load.
  pub(crate) fn take_reads(&self) -> Vec<GameSaveRead> {
    self.reads.try_iter().collect()
  }

  /// Lists every save, newest first, and answers `reply` with the entries `create` makes on the listing thread.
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

  /// Deletes the save `name` and its backup, and answers `reply` with the name it was shown by.
  pub fn delete(&self, name: SaveName, reply: Sender<GameSaveDeleteAnswer>) {
    let store: SaveStore = self.store.clone();
    let revision: Arc<AtomicU64> = Arc::clone(&self.revision);

    Self::spawn("game save delete", move || {
      let deleted: GameSaveDeleteAnswer = Self::delete_save(&store, &name);

      revision.fetch_add(1, Ordering::AcqRel);

      let _ = reply.send(deleted);
    });
  }

  /// Runs `work` on a thread named `name` and returns its handle. When the thread does not start, the error is logged
  /// and `work` is dropped with its reply channel, so the caller gets no answer.
  fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> Option<JoinHandle<()>> {
    thread::Builder::new()
      .name(name.to_owned())
      .spawn(work)
      .inspect_err(|error| log::error!("The {name} thread did not start: {error}"))
      .ok()
  }

  /// Reads the save `name` of `store`, or the last one written, and keeps `reply` with it.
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

  /// Deletes the save `name` of `store` and its backup, and returns the name it was shown by.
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

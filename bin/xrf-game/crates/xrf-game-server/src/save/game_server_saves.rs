use std::io;
use std::mem;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use xrf_game_save::{SaveListing, SaveName, SaveRead, SaveStore};

use crate::console::game_server_game::GameServerGame;
use crate::load::restore::game_restore::GameRestore;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_loading::GameSaveLoading;
use crate::save::game_save_loads::GameSaveLoads;
use crate::save::game_save_queue::GameSaveQueue;
use crate::save::game_save_read::GameSaveRead;
use crate::save::game_save_writing::GameSaveWriting;
use crate::save::game_saves_listed::GameSavesListed;

/// Saves of the run. Files are written, loaded and deleted on one thread, in the order asked ([`GameSaveQueue`]), and
/// never on the caller's.
///
/// A load asked while a save is being written waits for it. A save is refused while another is being written or a load
/// is being read, since the game it would keep is about to be replaced.
#[derive(Debug)]
pub struct GameServerSaves {
  store: SaveStore,
  queue: GameSaveQueue,
  is_writing: Arc<AtomicBool>,
  revision: Arc<AtomicU64>,
  loads: Arc<GameSaveLoads>,
  /// Sender for the queue, which sends the saves it read.
  read_sender: Sender<GameSaveRead>,
  reads: Receiver<GameSaveRead>,
}

impl GameServerSaves {
  /// Creates the saves kept in `directory`, which the first save creates.
  pub fn new(directory: PathBuf) -> Self {
    let (read_sender, reads) = mpsc::channel();

    Self {
      store: SaveStore::new(directory),
      queue: GameSaveQueue::new(),
      is_writing: Arc::new(AtomicBool::new(false)),
      revision: Arc::new(AtomicU64::new(0)),
      loads: Arc::default(),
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
    // The queue may hold loads besides the save, but only abandoned ones, which read nothing.
    if self.is_writing() {
      self.queue.finish();
    }
  }

  /// Saves the running `game` as `name`, or as the next quick save, and answers once written. The loop copies its state
  /// between ticks; the queue makes the thumbnail from `frame`, then encodes and writes. Refused at once while another
  /// save is being written or a load is being read.
  pub(crate) fn save(
    &self,
    game: GameServerGame<'_>,
    name: Option<SaveName>,
    frame: Option<GameSaveFrame>,
  ) -> Receiver<GameSaveAnswer> {
    let (reply, answer): (Sender<GameSaveAnswer>, Receiver<GameSaveAnswer>) = mpsc::channel();

    if self.loads.is_loading() {
      let _ = reply.send(Err(String::from("a save is being loaded")));

      return answer;
    }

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

    self.queue.push(move || {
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

  /// Reads the save `name`, or the last one written, as X-Ray's `load_last_save`, once the save being written is on
  /// disk. The save read waits in `take_reads`, whose taker answers `reply`; a failed or abandoned read answers `reply`
  /// with the reason.
  pub(crate) fn read(&self, name: Option<SaveName>, reply: Sender<GameLoadAnswer>) {
    let store: SaveStore = self.store.clone();
    let reads: Sender<GameSaveRead> = self.read_sender.clone();
    let loading: GameSaveLoading = self.loads.begin();

    self.queue.push(move || {
      let sent: Result<(), String> = if loading.is_abandoned() {
        Err(String::from(GameRestore::STOPPED))
      } else {
        Self::read_save(&store, name.as_ref(), &reply, loading).and_then(|read| {
          reads
            .send(read)
            .map_err(|SendError(_)| String::from(GameRestore::STOPPED))
        })
      };

      if let Err(reason) = sent {
        let _ = reply.send(Err(reason));
      }
    });
  }

  /// Takes the saves read since the last take, in order. The caller must restore or open each one and answer its load.
  pub(crate) fn take_reads(&self) -> Vec<GameSaveRead> {
    self.reads.try_iter().collect()
  }

  /// Abandons every load asked and not yet taken, so none replaces the game or the menu asked for after it.
  pub(crate) fn abandon_reads(&mut self) {
    let (read_sender, reads) = mpsc::channel();

    // A read under way ends by finding its receiver gone, and holds back no save of the next game.
    mem::take(&mut self.loads).abandon();
    self.read_sender = read_sender;

    for read in mem::replace(&mut self.reads, reads).try_iter() {
      let _ = read.reply.send(Err(String::from(GameRestore::STOPPED)));
    }
  }

  /// Lists every save, newest first, and answers `reply` with the entries `create` makes on the listing thread.
  ///
  /// It waits for no work of the queue, since a save appears in the directory only once it is whole.
  pub fn list<T: Send + 'static>(
    &self,
    reply: Sender<GameSavesListed<T>>,
    create: impl Fn(SaveListing) -> T + Send + 'static,
  ) {
    let store: SaveStore = self.store.clone();

    let listing: io::Result<JoinHandle<()>> =
      thread::Builder::new()
        .name(String::from("game saves list"))
        .spawn(move || {
          let listed: GameSavesListed<T> = store
            .list()
            .map(|listings: Vec<SaveListing>| listings.into_iter().map(&create).collect())
            .map_err(|error| format!("the saves did not list: {error}"));

          let _ = reply.send(listed);
        });

    // The reply channel is dropped with the work, so the caller learns that no answer comes.
    if let Err(error) = listing {
      log::error!("The saves did not list, as their thread did not start: {error}");
    }
  }

  /// Deletes the save `name` and its backup, and answers `reply` with the name it was shown by.
  pub fn delete(&self, name: SaveName, reply: Sender<GameSaveDeleteAnswer>) {
    let store: SaveStore = self.store.clone();
    let revision: Arc<AtomicU64> = Arc::clone(&self.revision);

    self.queue.push(move || {
      let deleted: GameSaveDeleteAnswer = Self::delete_save(&store, &name);

      revision.fetch_add(1, Ordering::AcqRel);

      let _ = reply.send(deleted);
    });
  }

  /// Reads the save `name` of `store`, or the last one written, and keeps `reply` and `loading` with it.
  fn read_save(
    store: &SaveStore,
    name: Option<&SaveName>,
    reply: &Sender<GameLoadAnswer>,
    loading: GameSaveLoading,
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
      loading,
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

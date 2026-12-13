use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use xrf_game_overlay::OverlayImage;
use xrf_game_save::{SaveListing, SaveName, SaveRead, SaveStore};

use crate::save::game_load_answer::GameLoadAnswer;
use crate::save::game_load_flight::GameLoadFlight;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
use crate::save::game_save_entry::GameSaveEntry;
use crate::save::game_save_job::GameSaveJob;
use crate::save::game_save_read_answer::GameSaveReadAnswer;
use crate::save::game_save_thumbnail::GameSaveThumbnail;
use crate::save::game_save_writing::GameSaveWriting;
use crate::save::game_saves_listed::GameSavesListed;

/// Presentation's saves: the store they are written to, the one save being written, how many writes and deletions
/// finished, which a listing shown is told stale by, and the loads on their way, which play settles each frame. Every
/// file is read, written or deleted on a thread of its own.
#[derive(Debug)]
pub(crate) struct GameSaves {
  /// Where saves are kept; `None` when the game has no directory of its own.
  store: Option<SaveStore>,
  is_writing: Arc<AtomicBool>,
  revision: Arc<AtomicU64>,
  flights: Vec<GameLoadFlight>,
}

impl GameSaves {
  /// Why a save or load is refused when the game has no directory to keep saves in.
  pub(crate) const NO_STORE: &'static str = "the game has no directory of its own to keep saves in";

  /// Creates the saves kept in `directory`, none without one.
  pub(crate) fn new(directory: Option<PathBuf>) -> Self {
    Self {
      store: directory.map(SaveStore::new),
      is_writing: Arc::new(AtomicBool::new(false)),
      revision: Arc::new(AtomicU64::new(0)),
      flights: Vec::new(),
    }
  }

  pub(crate) fn get_store(&self) -> Option<&SaveStore> {
    self.store.as_ref()
  }

  /// Returns how many writes and deletions finished, written or not: a listing taken at another revision may be stale.
  pub(crate) fn get_revision(&self) -> u64 {
    self.revision.load(Ordering::Acquire)
  }

  /// Writes `job` on a thread of its own, answering through `reply`; refused while another save is being written.
  pub(crate) fn write(&self, job: GameSaveJob, reply: Sender<GameSaveAnswer>) {
    let Some(writing) = GameSaveWriting::begin(&self.is_writing) else {
      let _ = reply.send(Err(String::from("another save is still being written")));

      return;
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
  }

  /// Reads the save named `name`, or the last save written with none, as X-Ray's `load_last_save`, on a thread of its
  /// own, keeping the load until play puts it in place.
  pub(crate) fn read(&mut self, name: Option<SaveName>, reply: Sender<GameLoadAnswer>) {
    let Some(store) = self.store.clone() else {
      let _ = reply.send(Err(String::from(Self::NO_STORE)));

      return;
    };
    let (sender, read): (Sender<GameSaveReadAnswer>, Receiver<GameSaveReadAnswer>) = mpsc::channel();

    if Self::spawn("game load", move || {
      let _ = sender.send(Self::read_save(&store, name));
    }) {
      self.flights.push(GameLoadFlight::Reading { reply, read });
    } else {
      let _ = reply.send(Err(String::from("the load's thread did not start")));
    }
  }

  /// Lists every save, newest first, on a thread of its own, answering through `reply`, with each thumbnail decoded
  /// when `is_pictured`.
  pub(crate) fn list(&self, is_pictured: bool, reply: Sender<GameSavesListed>) {
    let Some(store) = self.store.clone() else {
      let _ = reply.send(Err(String::from(Self::NO_STORE)));

      return;
    };

    Self::spawn("game saves list", move || {
      let listed: GameSavesListed = store
        .list()
        .map(|listings: Vec<SaveListing>| {
          listings
            .into_iter()
            .map(|listing: SaveListing| Self::create_entry(listing, is_pictured))
            .collect()
        })
        .map_err(|error| format!("the saves did not list: {error}"));

      let _ = reply.send(listed);
    });
  }

  /// Deletes the save named `name` and its backup on a thread of its own, answering through `reply` with the name it
  /// was shown by.
  pub(crate) fn delete(&self, name: SaveName, reply: Sender<GameSaveDeleteAnswer>) {
    let Some(store) = self.store.clone() else {
      let _ = reply.send(Err(String::from(Self::NO_STORE)));

      return;
    };
    let revision: Arc<AtomicU64> = Arc::clone(&self.revision);

    Self::spawn("game save delete", move || {
      let deleted: GameSaveDeleteAnswer = Self::delete_save(&store, &name);

      revision.fetch_add(1, Ordering::AcqRel);

      let _ = reply.send(deleted);
    });
  }

  /// Keeps `flight` until it lands.
  pub(crate) fn keep(&mut self, flight: GameLoadFlight) {
    self.flights.push(flight);
  }

  /// Takes the loads on their way, for play to settle and keep again those still flying.
  pub(crate) fn take_flights(&mut self) -> Vec<GameLoadFlight> {
    std::mem::take(&mut self.flights)
  }

  /// Creates the entry of `listing`, with its thumbnail decoded when `is_pictured` and it has one that decodes; one
  /// that does not is logged and left out, its row still listed.
  fn create_entry(listing: SaveListing, is_pictured: bool) -> GameSaveEntry {
    let thumbnail: Option<OverlayImage> = match &listing.summary {
      Ok(summary) if is_pictured && !summary.thumbnail.is_empty() => GameSaveThumbnail::decode(&summary.thumbnail)
        .inspect_err(|reason| log::warn!("Save '{}' shows no thumbnail: {reason}", listing.get_name()))
        .ok(),
      _ => None,
    };

    GameSaveEntry { listing, thumbnail }
  }

  /// Runs `work` on a thread named `name`, returning whether it started; one that did not is logged, and its work is
  /// dropped with the reply it holds, so its asker's receiver ends unanswered.
  fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> bool {
    match thread::Builder::new().name(name.to_owned()).spawn(work) {
      Ok(_) => true,
      Err(error) => {
        log::error!("The {name} thread did not start: {error}");

        false
      }
    }
  }

  /// Reads the save named `name` of `store`, or its last save written with none, with the name it is shown by.
  fn read_save(store: &SaveStore, name: Option<SaveName>) -> GameSaveReadAnswer {
    let listing: SaveListing = match &name {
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

    Ok((shown, read))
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

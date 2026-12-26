use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use xrf_game_save::{QuickSaves, SaveCompression, SaveFile, SaveHeader, SaveName, SaveSlot, SaveStore};

use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_frame::GameSaveFrame;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_save_written::GameSaveWritten;

/// Save written outside the loop's thread. Without a name it is the next quick save, and without a frame it has no
/// thumbnail.
pub(crate) struct GameSaveJob {
  pub(crate) snapshot: Receiver<GameSaveSnapshot>,
  pub(crate) frame: Option<GameSaveFrame>,
  pub(crate) context: Arc<GameSaveContext>,
  pub(crate) store: SaveStore,
  pub(crate) name: Option<SaveName>,
  /// Time of the request, from which the save's duration counts.
  pub(crate) asked: Instant,
}

impl GameSaveJob {
  /// Maximum wait for the loop's snapshot, which a held loop answers too.
  const SNAPSHOT_WAIT: Duration = Duration::from_secs(10);

  /// Maximum wait for the thumbnail's frame, from the request. A hidden window never draws one, so the save is then
  /// written without it.
  const FRAME_WAIT: Duration = Duration::from_secs(2);

  /// Takes the snapshot and the thumbnail, then encodes, compresses and writes the save.
  pub(crate) fn run(self) -> GameSaveAnswer {
    let snapshot: GameSaveSnapshot = self
      .snapshot
      .recv_timeout(Self::SNAPSHOT_WAIT)
      .map_err(|_| String::from("the game's loop gave no snapshot of its state"))?;
    let snapped: Duration = self.asked.elapsed();
    // Requested right after the snapshot, so the picture shows the saved moment.
    let thumbnail: Vec<u8> = self
      .frame
      .map(|frame| Self::read_thumbnail(frame, self.asked))
      .unwrap_or_default();
    let framed: Duration = self.asked.elapsed();
    let body: Vec<u8> = snapshot
      .saved
      .encode(&self.context.get_keys())
      .map_err(|error| format!("the game's state did not encode: {error}"))?;
    let encoded: Duration = self.asked.elapsed();
    let raw_bytes: usize = body.len();
    let (slot, name): (SaveSlot, SaveName) = Self::find_slot(&self.store, self.name)?;
    let header: SaveHeader = snapshot.create_header(&self.context, &name, GameSaveListing::get_now_unix_ms());
    let bytes: Vec<u8> = SaveFile {
      header,
      thumbnail,
      body,
    }
    .encode(SaveCompression::default())
    .map_err(|error| format!("the save did not encode: {error}"))?;
    let path: PathBuf = self
      .store
      .write(&slot, &bytes)
      .map_err(|error| format!("the save was not written: {error}"))?;
    let elapsed: Duration = self.asked.elapsed();

    log::info!(
      "Saved '{}' in slot '{slot}' at tick {}: {} bytes, {raw_bytes} before compression; snapshot {snapped:.1?}, \
       thumbnail {framed:.1?}, encoded {encoded:.1?}, file written {elapsed:.1?} from the ask",
      name.as_str(),
      snapshot.tick,
      bytes.len()
    );

    Ok(GameSaveWritten {
      name,
      path,
      bytes: bytes.len(),
      raw_bytes,
      tick: snapshot.tick,
      elapsed,
    })
  }

  /// Finds the slot and name of the save: the slot `store` gives `name`, or the next quick save.
  fn find_slot(store: &SaveStore, name: Option<SaveName>) -> Result<(SaveSlot, SaveName), String> {
    match name {
      Some(name) => store
        .find_slot(&name)
        .map(|slot| (slot, name))
        .map_err(|error| format!("the saves did not list: {error}")),
      None => {
        let quick: QuickSaves = QuickSaves::DEFAULT;
        let number: usize = quick.find_next(
          &store
            .read_listings(&quick.get_slots())
            .map_err(|error| format!("the quick saves did not list: {error}"))?,
        );

        Ok((SaveSlot::quick(number), SaveName::quick(number)))
      }
    }
  }

  /// Returns the thumbnail from `frame` within the time left from `asked`. Logs a warning and returns an empty one when
  /// no frame came or it did not encode.
  fn read_thumbnail(frame: GameSaveFrame, asked: Instant) -> Vec<u8> {
    frame(Self::FRAME_WAIT.saturating_sub(asked.elapsed())).unwrap_or_else(|reason| {
      log::warn!("The save has no thumbnail: {reason}");
      Vec::new()
    })
  }
}

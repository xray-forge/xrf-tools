use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_save::{
  QuickSaves, SaveCompression, SaveFile, SaveHeader, SaveLevel, SaveMoment, SaveName, SavePart, SaveSlot, SaveStore,
};
use xrf_renderer_contract::RenderCapture;

use crate::record::game_state_digest::GameStateDigest;
use crate::save::game_save_answer::GameSaveAnswer;
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_save_snapshot::GameSaveSnapshot;
use crate::save::game_save_thumbnail::GameSaveThumbnail;
use crate::save::game_save_written::GameSaveWritten;
use crate::state::game_saved::GameSaved;

/// A save written off the loop's thread: the snapshot the loop takes between ticks, the frame shown for its thumbnail,
/// the session's context, the level it stands on, and the store and name it is written under, the next quick save
/// with none.
pub(crate) struct GameSaveJob {
  pub snapshot: Receiver<GameSaveSnapshot>,
  pub frame: Receiver<XrfResult<RenderCapture>>,
  pub context: Arc<GameSaveContext>,
  pub level: String,
  pub store: SaveStore,
  pub name: Option<SaveName>,
  /// When the save was asked, from which its time counts.
  pub asked: Instant,
}

impl GameSaveJob {
  /// Longest wait for the loop's snapshot, which a held loop answers too.
  const SNAPSHOT_WAIT: Duration = Duration::from_secs(10);

  /// Longest wait for the thumbnail's frame, which a hidden window never draws; the save is written without one after.
  const FRAME_WAIT: Duration = Duration::from_secs(2);

  /// Takes the snapshot, digests and encodes it, adds the thumbnail, compresses and writes the save, returning what was
  /// written or why nothing was.
  pub(crate) fn run(self) -> GameSaveAnswer {
    let snapshot: GameSaveSnapshot = self
      .snapshot
      .recv_timeout(Self::SNAPSHOT_WAIT)
      .map_err(|_| String::from("the game's loop gave no snapshot of its state"))?;
    let snapped: Duration = self.asked.elapsed();
    let digest: GameStateDigest = GameStateDigest::of_saved(snapshot.tick, &snapshot.saved);
    let body: Vec<u8> = snapshot
      .saved
      .encode(&self.context.get_keys())
      .map_err(|error| format!("the game's state did not encode: {error}"))?;
    let encoded: Duration = self.asked.elapsed();
    let raw_bytes: usize = body.len();
    let (slot, name): (SaveSlot, SaveName) = self.find_slot()?;
    let header: SaveHeader = SaveHeader {
      name: name.to_string(),
      origin: self.context.create_origin(SaveLevel {
        name: self.level.clone(),
        identity: snapshot.level_identity,
      }),
      moment: SaveMoment {
        tick: snapshot.tick,
        game_ms: snapshot.game_ms,
        time_of_day_s: snapshot.time_of_day_s,
        written_unix_ms: GameSaveListing::get_now_unix_ms(),
      },
      player: snapshot.player,
      seed: snapshot.seed,
      parts: GameSaved::PARTS
        .iter()
        .map(|(name, version)| SavePart {
          name: (*name).to_owned(),
          version: *version,
        })
        .collect(),
      migrations: Vec::new(),
      digest: digest.get_value(),
    };
    let thumbnail: Vec<u8> = self.read_thumbnail();
    let bytes: Vec<u8> = SaveFile {
      header,
      thumbnail,
      body,
    }
    .encode(SaveCompression::default())
    .map_err(|error| format!("the save did not encode: {error}"))?;
    let framed: Duration = self.asked.elapsed();
    let path: PathBuf = self
      .store
      .write(&slot, &bytes)
      .map_err(|error| format!("the save was not written: {error}"))?;
    let elapsed: Duration = self.asked.elapsed();

    log::info!(
      "Saved '{}' in slot '{slot}' at tick {}: {} bytes, {raw_bytes} before compression; snapshot {snapped:.1?}, \
       encoded {encoded:.1?}, thumbnail and file {framed:.1?}, written {elapsed:.1?} from the ask",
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

  /// Returns the slot the save is written in and the name it keeps: the slot of the save named so or one of its own, or
  /// with no name the next quick-save's.
  fn find_slot(&self) -> Result<(SaveSlot, SaveName), String> {
    match &self.name {
      Some(name) => self
        .store
        .find_slot(name)
        .map(|slot| (slot, name.clone()))
        .map_err(|error| format!("the saves did not list: {error}")),
      None => {
        let quick: QuickSaves = QuickSaves::DEFAULT;
        let number: usize = quick.find_next(
          &self
            .store
            .read_listings(&quick.get_slots())
            .map_err(|error| format!("the quick saves did not list: {error}"))?,
        );

        Ok((SaveSlot::quick(number), SaveName::quick(number)))
      }
    }
  }

  /// Returns the thumbnail of the frame shown at the ask, empty when none came in time or it did not encode.
  fn read_thumbnail(&self) -> Vec<u8> {
    let wait: Duration = Self::FRAME_WAIT.saturating_sub(self.asked.elapsed());
    let thumbnail: Result<Vec<u8>, String> = match self.frame.recv_timeout(wait) {
      Ok(Ok(capture)) => GameSaveThumbnail::encode(&capture),
      Ok(Err(error)) => Err(format!("the renderer read no frame back: {error}")),
      Err(_) => Err(String::from("no frame was drawn in time")),
    };

    thumbnail.unwrap_or_else(|reason| {
      log::warn!("The save has no thumbnail: {reason}");
      Vec::new()
    })
  }
}

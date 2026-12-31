use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_save::{SaveCompression, SaveFile, SaveName};
use xrf_game_state::GameState;

use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;

/// Codec of a whole save file, without a thumbnail, for saves kept outside the store: the loads of a recording and the
/// save-load round trip.
#[derive(Clone)]
pub(crate) struct GameSaveCodec {
  /// Save context of the session.
  pub(crate) context: Arc<GameSaveContext>,
}

impl GameSaveCodec {
  /// Written time of the codec's saves. They are never listed, so they need no clock, and the same state always writes
  /// the same bytes.
  pub(crate) const UNLISTED_WRITTEN_UNIX_MS: u64 = 0;

  /// Writes `state`, between ticks at `tick`, as a save file named `name`.
  ///
  /// # Errors
  ///
  /// Returns an error for an invalid save name, or a state or file that does not encode.
  pub(crate) fn encode(&self, tick: u64, state: &GameState, name: &str) -> XrfResult<Vec<u8>> {
    let snapshot: GameSaveSnapshot = GameSaveSnapshot::of(tick, state);
    let name: SaveName = SaveName::new(name)?;

    SaveFile {
      header: snapshot.create_header(&self.context, &name, Self::UNLISTED_WRITTEN_UNIX_MS),
      thumbnail: Vec::new(),
      body: snapshot.saved.encode(&self.context.get_keys())?,
    }
    .encode(SaveCompression::default())
  }

  /// Reads the save file `bytes`, written at `tick`, and loads it into `state`. The caller must check the returned
  /// differences, notes and proof.
  ///
  /// # Errors
  ///
  /// Returns an error, with `state` unchanged, for a file that does not read, a save of another tick, or a load
  /// `GameSaveLoad::apply` refuses.
  pub(crate) fn load(&self, tick: u64, state: &mut GameState, bytes: &[u8]) -> XrfResult<GameSaveLoad> {
    let SaveFile {
      header,
      thumbnail: _,
      body,
    } = SaveFile::decode(bytes)?;

    if header.moment.tick != tick {
      return Err(XrfError::invalid(format!(
        "the save stands at tick {} where it was written at {tick}",
        header.moment.tick
      )));
    }

    GameSaveLoad::apply(state, &header, &body, &self.context)
  }

  /// Loads the save file `bytes`, written at `tick` by this same game, into `state`, as a new process does: into fresh
  /// caches. The caller compares the digests of the two states.
  ///
  /// # Errors
  ///
  /// Returns an error as [`load`](Self::load) does, and for another origin or a read that skipped, defaulted or dropped
  /// anything.
  pub(crate) fn load_whole(&self, tick: u64, state: &mut GameState, bytes: &[u8]) -> XrfResult<()> {
    state.caches.clear();

    let load: GameSaveLoad = self.load(tick, state, bytes)?;

    if let Some(difference) = load.differences.first() {
      return Err(XrfError::invalid(format!(
        "the save names another origin than the game that wrote it: {difference}"
      )));
    }

    if let Some(note) = load.notes.first() {
      return Err(XrfError::invalid(format!(
        "the state did not read back whole, {} notes, the first: {note}",
        load.notes.len()
      )));
    }

    Ok(())
  }
}

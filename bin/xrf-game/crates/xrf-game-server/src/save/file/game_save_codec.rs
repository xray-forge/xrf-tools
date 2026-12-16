use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_save::{SaveCompression, SaveFile, SaveName};
use xrf_game_state::GameState;

use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;

/// Writes the state as the whole save file a player's save writes, without its thumbnail, and loads one back, for saves
/// kept beside the game rather than in its store: the loads a recording keeps and the save-load round trip.
#[derive(Clone)]
pub(crate) struct GameSaveCodec {
  /// What the session's saves name the game by.
  pub(crate) context: Arc<GameSaveContext>,
}

impl GameSaveCodec {
  /// Written time of a save no player lists: the codec's saves live in a recording or a round trip, never in the store
  /// whose listing reads the time, so they read no clock and the same state writes the same bytes.
  pub(crate) const UNLISTED_WRITTEN_UNIX_MS: u64 = 0;

  /// Writes `state`, standing at `tick` between two ticks, as a save file named `name`.
  ///
  /// # Errors
  ///
  /// Returns an error for a name a save cannot take, or a state or file that does not encode.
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

  /// Reads the save file `bytes`, written at `tick`, and loads it in place of `state`, answering what the load says of
  /// it: its origin's differences, the reader's notes and the proof, for the caller to weigh.
  ///
  /// # Errors
  ///
  /// Returns an error, with the state as it was, for a file that does not read, a save of another tick, or a load
  /// refused (`GameSaveLoad::apply`).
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
}

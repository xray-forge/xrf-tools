use xrf_error::XrfResult;
use xrf_game_archive::{Archived, StateEncoder, StateKeys, StateReadMode, StateReadNote, StateReader, StateResources};
use xrf_game_world::GameWorld;

use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_stores::GameStores;
use crate::state::level::game_saved_level::GameSavedLevel;

/// Saved parts of the game state, copied from the running game between ticks. A save encodes them off the loop's
/// thread, and a load puts them in place.
///
/// They write the same as [`GameState::write_saved`](crate::state::game_state::GameState::write_saved), which a test
/// pins, so [`GameStateDigest::of_saved`](crate::state::digest::game_state_digest::GameStateDigest::of_saved) equals
/// the game's digest.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameSaved {
  #[archived(required)]
  pub world: GameWorld<GameStores>,
  #[archived(required)]
  pub progress: GameProgress,
  /// Optional: a save made before rules existed gets the default ones, with a read note.
  pub rules: GameRules,
  #[archived(required)]
  pub level: GameSavedLevel,
}

impl GameSaved {
  /// Names and versions of the saved parts. A version changes only when a migration must read the part's older meaning.
  pub const PARTS: [(&'static str, u32); 4] = [("world", 1), ("progress", 1), ("rules", 1), ("level", 1)];

  /// Encodes the parts as a save's body, naming game data by `keys`.
  ///
  /// # Errors
  ///
  /// Returns an error when the encoding does not finish.
  pub fn encode(&self, keys: &StateKeys<'_>) -> XrfResult<Vec<u8>> {
    let mut encoder: StateEncoder<'_> = StateEncoder::new(keys);

    self.write(&mut encoder);

    encoder.finish()
  }

  /// Reads a save's body tolerantly, finding game data by `keys` and creatures' body models through `resources`.
  ///
  /// The notes list what was skipped: fields added or removed since, and entries that name missing data.
  ///
  /// # Errors
  ///
  /// Returns an error when the body is damaged or lacks a required part.
  pub(crate) fn decode(
    body: &[u8],
    keys: &StateKeys<'_>,
    resources: &mut dyn StateResources,
  ) -> XrfResult<(Self, Vec<StateReadNote>)> {
    let mut reader: StateReader<'_> = StateReader::new(body, StateReadMode::Tolerant, keys)?.with_resources(resources);
    let saved: Self = reader.read_whole()?;

    Ok((saved, reader.get_notes().to_vec()))
  }
}

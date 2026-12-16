use xrf_error::XrfResult;
use xrf_game_archive::{Archived, StateEncoder, StateKeys, StateReadMode, StateReadNote, StateReader, StateResources};
use xrf_game_world::GameWorld;

use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_stores::GameStores;
use crate::state::level::game_saved_level::GameSavedLevel;

/// The parts of the game's state a save keeps, copied from the running game between ticks: what a save encodes and
/// writes off the loop's thread, and what a load reads and puts in place. It writes as
/// [`GameState::write_saved`](crate::state::game_state::GameState::write_saved) does, which a test pins, so its digest
/// ([`GameStateDigest::of_saved`](crate::state::digest::game_state_digest::GameStateDigest::of_saved)) is the game's.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct GameSaved {
  #[archived(required)]
  pub(crate) world: GameWorld<GameStores>,
  #[archived(required)]
  pub(crate) progress: GameProgress,
  /// Not required: a save from before the game kept its rules plays by the default ones, said by a read note.
  pub(crate) rules: GameRules,
  #[archived(required)]
  pub level: GameSavedLevel,
}

impl GameSaved {
  /// The parts the body holds, by name, with the version their meaning was written at; a part's version moves only when
  /// a migration must read its older meaning.
  pub const PARTS: [(&'static str, u32); 4] = [("world", 1), ("progress", 1), ("rules", 1), ("level", 1)];

  /// Encodes it as a save's body, naming game data by `keys`.
  ///
  /// # Errors
  ///
  /// When the encoding does not finish.
  pub fn encode(&self, keys: &StateKeys<'_>) -> XrfResult<Vec<u8>> {
    let mut encoder: StateEncoder<'_> = StateEncoder::new(keys);

    self.write(&mut encoder);

    encoder.finish()
  }

  /// Reads a save's body tolerantly, its game data found again by `keys` and its creatures' hitbox sets through
  /// `resources`, with what the reading passed over: fields added or removed since, and entries naming data gone.
  ///
  /// # Errors
  ///
  /// When the body is damaged or lacks a part no default stands for.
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

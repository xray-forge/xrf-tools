use xrf_game_archive::{Archived, FieldDigests, StateWriter};

use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_state::GameState;

/// The state's digest and its fields' beside it, taken in one walk: the tick as the field `tick`, then each part
/// [`GameState::write_saved`] writes, by its path to [`GameStateDigests::DEPTH`] field names (`world.stores.intents`,
/// `level.graph_level`). Every state names the same fields in the same order, so a recording names them once and keeps
/// a value of each beside each digest, and a replay parting from it tells which fields moved.
#[derive(Debug)]
pub struct GameStateDigests {
  /// The digest of the whole state, [`GameStateDigest::of`]'s.
  pub whole: GameStateDigest,
  /// The digest of each field.
  pub fields: FieldDigests,
}

impl GameStateDigests {
  /// Most field names a field's path holds: the world's stores and tables one by one, the rest by part.
  pub const DEPTH: usize = 3;

  /// Computes the digests of `state` at `tick`.
  pub fn of(tick: u64, state: &GameState) -> Self {
    xrf_profiler::scope!("state digests");

    let mut fields: FieldDigests = FieldDigests::at_depth(Self::DEPTH);

    fields.begin_struct();
    fields.write_field("tick");
    tick.write(&mut fields);
    fields.end_struct();
    state.write_saved(&mut fields);

    Self {
      whole: GameStateDigest::new(fields.get_whole()),
      fields,
    }
  }

  /// Lists the fields by path, in the order the state writes them.
  pub fn list_fields(&self) -> Vec<String> {
    self.fields.list_paths().map(String::from).collect()
  }

  /// Returns the value of the field at `path` a recording keeps: its digest's low 32 bits; `None` for a field the state
  /// does not name.
  pub fn get_value(&self, path: &str) -> Option<u32> {
    self.fields.get_hash(path).map(|hash| hash as u32)
  }
}

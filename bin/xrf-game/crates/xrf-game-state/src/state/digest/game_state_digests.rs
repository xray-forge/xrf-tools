use xrf_game_serialization::{FieldDigests, StateSerialize, StateWriter};

use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_state::GameState;

/// Digest of the state and of each of its fields, taken in one walk.
///
/// The fields are the tick as `tick`, then each part [`GameState::write_saved`] writes, by a path of at most three
/// names (`world.stores.intents`, `level.graph_level`). Every state has the same fields in the same order, so a
/// recording names them once and stores a value of each beside each digest. A replay that differs can then report which
/// fields moved.
#[derive(Debug)]
pub struct GameStateDigests {
  /// Digest of the whole state, equal to [`GameStateDigest::of`].
  pub whole: GameStateDigest,
  /// Digest of each field.
  pub fields: FieldDigests,
}

impl GameStateDigests {
  /// Maximum number of names in a field's path: the world's stores and tables one by one, the rest by part.
  const DEPTH: usize = 3;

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

  /// Returns the value a recording keeps for the field at `path`: the low 32 bits of its digest; `None` for an unknown
  /// field.
  pub fn get_value(&self, path: &str) -> Option<u32> {
    self.fields.get_hash(path).map(|hash| hash as u32)
  }
}

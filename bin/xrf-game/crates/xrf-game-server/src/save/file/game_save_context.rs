use std::sync::Arc;

use xrf_build_info::BuildInfo;
use xrf_game_save::{SaveBuild, SaveKeySpace, SaveLevel, SaveOrigin};
use xrf_game_serialization::StateKeys;
use xrf_game_state::GameStaticData;

/// Identity of the session in its saves: the build, the player's creature and the key tables that name the game data.
/// The tables are shared with the state's static data, which no step writes, so a save can encode outside the loop's
/// thread.
#[derive(Debug)]
pub struct GameSaveContext {
  build: SaveBuild,
  actor: String,
  static_data: Arc<GameStaticData>,
}

impl GameSaveContext {
  /// Creates the context of a session with `static_data`, read for a player of entity `actor`, run by `build`.
  pub(crate) fn new(actor: String, static_data: &Arc<GameStaticData>, build: &BuildInfo) -> Self {
    Self {
      build: SaveBuild {
        version: build.version.to_owned(),
        commit: build.commit.map(str::to_owned),
        is_dirty: build.is_dirty,
      },
      actor,
      static_data: Arc::clone(static_data),
    }
  }

  /// Returns the entity of the player's creature, whose settings the session's static data has.
  pub(crate) fn get_actor(&self) -> &str {
    &self.actor
  }

  /// Returns the key tables that name game data in a save.
  pub(crate) fn get_keys(&self) -> StateKeys<'_> {
    self.static_data.get_state_keys()
  }

  /// Creates the origin of a save of this session on `level`. It lists every table that the save's body names by key.
  pub fn create_origin(&self, level: SaveLevel) -> SaveOrigin {
    SaveOrigin {
      build: self.build.clone(),
      level,
      key_spaces: self.get_keys().iter().map(SaveKeySpace::of).collect(),
    }
  }
}

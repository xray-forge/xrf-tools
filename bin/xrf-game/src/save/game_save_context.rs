use xrf_build_info::{BuildInfo, build_info};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_effects::EffectDefinitions;
use xrf_game_objects::StateKeys;
use xrf_game_save::{SaveBuild, SaveKeySpace, SaveLevel, SaveOrigin};

use crate::state::game_static_data::GameStaticData;

/// What a session's saves name the game by, kept from its start: the build, the spawn it started from and the key
/// spaces its game data is named by, whose tables a save off the loop's thread encodes with. The data never changes
/// within a session, so the copy is taken once.
#[derive(Debug)]
pub(crate) struct GameSaveContext {
  build: SaveBuild,
  spawn: String,
  effects: EffectDefinitions,
  attributes: AttributeRegistry,
}

impl GameSaveContext {
  /// Creates the context of a session started from `spawn` with `static_data`, built by this binary.
  pub(crate) fn new(spawn: String, static_data: &GameStaticData) -> Self {
    let build: BuildInfo = build_info!();

    Self {
      build: SaveBuild {
        version: build.version.to_owned(),
        commit: build.commit.map(str::to_owned),
        is_dirty: build.is_dirty,
      },
      spawn,
      effects: static_data.effects.clone(),
      attributes: static_data.attributes.clone(),
    }
  }

  /// Returns the spawn the session started from.
  pub(crate) fn get_spawn(&self) -> &str {
    &self.spawn
  }

  /// Returns the key tables a save names game data by, in the order the state's own name them.
  pub(crate) fn get_keys(&self) -> StateKeys<'_> {
    StateKeys::default().with(&self.effects).with(&self.attributes)
  }

  /// Creates the origin of a save of this session standing on `level`.
  pub(crate) fn create_origin(&self, level: SaveLevel) -> SaveOrigin {
    SaveOrigin {
      build: self.build.clone(),
      spawn: self.spawn.clone(),
      level,
      key_spaces: vec![SaveKeySpace::of(&self.effects), SaveKeySpace::of(&self.attributes)],
    }
  }
}

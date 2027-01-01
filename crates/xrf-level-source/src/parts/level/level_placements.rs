use xray_level::{
  LevelEnvModFile, LevelFogVolFile, LevelGameFile, LevelPsStaticFile, LevelSndEnvFile, LevelSndStaticFile,
};

use crate::level::UnreadableLevelFile;

/// Particles, static sounds, sound environments, fog volumes, environment modifiers and respawn points of a level, one
/// per companion file. A missing file is `None`, and so is one that does not read, which is logged and listed.
#[derive(Debug, Default)]
pub struct LevelPlacements {
  pub particles: Option<LevelPsStaticFile>,
  pub sounds: Option<LevelSndStaticFile>,
  pub sound_environments: Option<LevelSndEnvFile>,
  pub fog_volumes: Option<LevelFogVolFile>,
  pub env_modifiers: Option<LevelEnvModFile>,
  pub game: Option<LevelGameFile>,
  /// Files that are there and do not read.
  pub unreadable: Vec<UnreadableLevelFile>,
}

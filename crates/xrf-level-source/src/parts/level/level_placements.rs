use xray_level::{
  LevelEnvModFile, LevelFogVolFile, LevelGameFile, LevelPsStaticFile, LevelSndEnvFile, LevelSndStaticFile,
};

/// Particles, static sounds, sound environments, fog volumes, environment modifiers and respawn points of a level, one
/// per companion file. A missing or unreadable file is `None`, and an unreadable one is logged.
#[derive(Debug, Default)]
pub struct LevelPlacements {
  pub particles: Option<LevelPsStaticFile>,
  pub sounds: Option<LevelSndStaticFile>,
  pub sound_environments: Option<LevelSndEnvFile>,
  pub fog_volumes: Option<LevelFogVolFile>,
  pub env_modifiers: Option<LevelEnvModFile>,
  pub game: Option<LevelGameFile>,
}

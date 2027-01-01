use serde::{Deserialize, Serialize};
use xray_level::{
  LevelEnvModFile, LevelFogVolFile, LevelGameFile, LevelPsStaticFile, LevelSndEnvFile, LevelSndStaticFile,
};

/// Companion file a placement is read from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelPlacementFile {
  /// `level.ps_static`.
  Particles,
  /// `level.snd_static`.
  Sounds,
  /// `level.snd_env`.
  SoundEnvironments,
  /// `level.fog_vol`.
  FogVolumes,
  /// `level.env_mod`.
  EnvModifiers,
  /// Respawn points of `level.game`.
  RespawnPoints,
}

impl LevelPlacementFile {
  /// Returns the file's name in the directory of its level.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Particles => LevelPsStaticFile::FILE_NAME,
      Self::Sounds => LevelSndStaticFile::FILE_NAME,
      Self::SoundEnvironments => LevelSndEnvFile::FILE_NAME,
      Self::FogVolumes => LevelFogVolFile::FILE_NAME,
      Self::EnvModifiers => LevelEnvModFile::FILE_NAME,
      Self::RespawnPoints => LevelGameFile::FILE_NAME,
    }
  }
}

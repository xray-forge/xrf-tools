use xray_level::{LevelAiFile, LevelGameFile};
use xray_spawn::LevelSpawnFile;
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

/// Gamedata paths of the files of one level that a game spawn is built from.
pub(crate) struct GameSpawnLevelFiles {
  pub(crate) ai_map: XrayLogicalPath,
  pub(crate) spawn: XrayLogicalPath,
  /// Patrols of the level; a level without this file has none.
  pub(crate) game: XrayLogicalPath,
}

impl GameSpawnLevelFiles {
  /// Creates the paths for the level with the directory `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when no directory can have that name.
  pub(crate) fn of(name: &str) -> XrfResult<Self> {
    let level: XrayLogicalPath = XrayLogicalPath::new(&format!("levels\\{name}"))?;

    Ok(Self {
      ai_map: level.join(LevelAiFile::FILE_NAME)?,
      spawn: level.join(LevelSpawnFile::FILE_NAME)?,
      game: level.join(LevelGameFile::FILE_NAME)?,
    })
  }
}

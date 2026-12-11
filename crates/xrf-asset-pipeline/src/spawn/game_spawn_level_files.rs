use xrf_error::XrfResult;
use xrf_level::{LevelAiFile, LevelGameFile};
use xrf_spawn::LevelSpawnFile;
use xrf_vfs::XrayLogicalPath;

/// Where a gamedata holds the files of one level its spawn is built from.
pub(crate) struct GameSpawnLevelFiles {
  pub(crate) ai_map: XrayLogicalPath,
  pub(crate) spawn: XrayLogicalPath,
  /// A level without one has no patrols.
  pub(crate) game: XrayLogicalPath,
}

impl GameSpawnLevelFiles {
  /// Those of the level whose directory is `name`.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is none a directory could have.
  pub(crate) fn of(name: &str) -> XrfResult<Self> {
    let level: XrayLogicalPath = XrayLogicalPath::new(&format!("levels\\{name}"))?;

    Ok(Self {
      ai_map: level.join(LevelAiFile::FILE_NAME)?,
      spawn: level.join(LevelSpawnFile::FILE_NAME)?,
      game: level.join(LevelGameFile::FILE_NAME)?,
    })
  }
}

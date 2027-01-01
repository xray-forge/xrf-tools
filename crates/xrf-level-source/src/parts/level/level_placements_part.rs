use std::sync::Arc;

use xray_level::{
  LevelEnvModFile, LevelFogVolFile, LevelGameFile, LevelPsStaticFile, LevelSndEnvFile, LevelSndStaticFile,
};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::SelectedLevel;
use crate::parts::level::companion_files::CompanionFiles;
use crate::parts::level::level_placements::LevelPlacements;

/// Change event name of the placements part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_PLACEMENTS_PART: &str = "placements";

/// Placements of a level's companion files, read on first request and kept.
pub struct LevelPlacementsPart;

impl SessionPart for LevelPlacementsPart {
  type Value = Arc<LevelPlacements>;

  const NAME: &'static str = LEVEL_PLACEMENTS_PART;
}

impl LevelPlacementsPart {
  /// Returns the open level's placements, each file read through `search` on first request.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Arc<LevelPlacements> {
    current.parts.get_or_record::<Self>(search, |search| {
      let mut files: CompanionFiles<'_> = CompanionFiles {
        source: &current.source,
        search,
        unreadable: Vec::new(),
      };

      Arc::new(LevelPlacements {
        particles: files.read(LevelPsStaticFile::FILE_NAME, LevelPsStaticFile::read_from_bytes),
        sounds: files.read(LevelSndStaticFile::FILE_NAME, LevelSndStaticFile::read_from_bytes),
        sound_environments: files.read(LevelSndEnvFile::FILE_NAME, LevelSndEnvFile::read_from_bytes),
        fog_volumes: files.read(LevelFogVolFile::FILE_NAME, LevelFogVolFile::read_from_bytes),
        env_modifiers: files.read(LevelEnvModFile::FILE_NAME, LevelEnvModFile::read_from_bytes),
        game: files.read(LevelGameFile::FILE_NAME, LevelGameFile::read_from_bytes),
        unreadable: files.unreadable,
      })
    })
  }
}

use std::sync::Arc;

use xrf_level_source::SelectedLevel;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::sound::{LevelSoundFileCache, LevelSoundFiles};

/// Change event name of the sound files part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SOUND_FILES_PART: &str = "soundFiles";

/// Session part holding the definitions of the level's sounds, and the sound files it names, each read on first
/// request.
///
/// Every read is recorded, so a file change invalidates this part and the renderer parts read from it.
pub(crate) struct LevelSoundFilesPart;

impl SessionPart for LevelSoundFilesPart {
  type Value = Arc<LevelSoundFileCache>;

  const NAME: &'static str = LEVEL_SOUND_FILES_PART;
}

impl LevelSoundFilesPart {
  /// Returns the open level's sound definitions with the files read so far, reading the definitions on first request.
  pub(crate) fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Arc<LevelSoundFileCache> {
    current.parts.get_or_record::<Self>(search, |search| {
      Arc::new(LevelSoundFileCache::read(&current.source, search))
    })
  }

  /// Runs `read` with the open level's sound files, recording reads as this part's inputs.
  pub(crate) fn with_files<T>(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    read: impl FnOnce(&LevelSoundFiles<'_>) -> T,
  ) -> T {
    let cache: Arc<LevelSoundFileCache> = Self::get(current, search);

    current
      .parts
      .record::<Self, T>(search, |search| read(&LevelSoundFiles::new(search, &cache)))
  }
}

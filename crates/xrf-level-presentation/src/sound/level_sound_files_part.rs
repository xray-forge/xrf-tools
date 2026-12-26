use std::sync::{Arc, Mutex};

use xrf_collections::HashMap;
use xrf_level_source::SelectedLevel;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::sound::{LevelSoundFileEntry, LevelSoundFiles};

/// Change event name of the sound files part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SOUND_FILES_PART: &str = "soundFiles";

/// Session part holding the sound files a level names, each read on first request.
///
/// Every read is recorded, so a file change invalidates this part and the renderer parts read from it.
pub(crate) struct LevelSoundFilesPart;

impl SessionPart for LevelSoundFilesPart {
  type Value = Arc<Mutex<HashMap<String, LevelSoundFileEntry>>>;

  const NAME: &'static str = LEVEL_SOUND_FILES_PART;

  // The part is built empty, so its build never reaches Rayon.
  const IS_POOLED: bool = false;
}

impl LevelSoundFilesPart {
  /// Runs `read` with the open level's sound files, recording reads as this part's inputs.
  pub(crate) fn with_files<T>(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    read: impl FnOnce(&LevelSoundFiles<'_>) -> T,
  ) -> T {
    let known: Arc<Mutex<HashMap<String, LevelSoundFileEntry>>> = current
      .parts
      .get_or_init::<Self>(|| Arc::new(Mutex::new(HashMap::new())));

    current
      .parts
      .record::<Self, T>(search, |search| read(&LevelSoundFiles::new(search, &known)))
  }
}

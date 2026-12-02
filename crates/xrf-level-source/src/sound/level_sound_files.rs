use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_sound::{SoundFile, XRaySoundParameters};
use xrf_vfs::{XrayInputAnswer, XraySearch};
use xrf_world::{WorldSound, WorldSoundInfo};

use crate::sound::LevelSoundFileEntry;

/// Sounds a level names, each read once per snapshot (`LevelSoundFilesPart`) for length, channels and source
/// parameters. Ogg files are read whole, since their length is on the last page.
pub(crate) struct LevelSoundFiles<'a> {
  search: &'a XraySearch,
  /// Results by reference, kept by the part for every reader and carried to later snapshots.
  known: &'a Mutex<HashMap<String, LevelSoundFileEntry>>,
}

impl<'a> LevelSoundFiles<'a> {
  pub(crate) fn new(search: &'a XraySearch, known: &'a Mutex<HashMap<String, LevelSoundFileEntry>>) -> Self {
    Self { search, known }
  }

  /// Returns the Ogg path under `$game_sounds$` for a sound reference.
  pub(crate) fn resolve_path(reference: &str) -> String {
    format!("sounds\\{}.ogg", reference.trim())
  }

  /// Returns the sound `reference` names, without info when missing or not loadable. A kept result is reused only when
  /// the reader's snapshot answers the file the same way, so stale reads from older snapshots never serve newer ones.
  pub(crate) fn get(&self, reference: &str) -> WorldSound {
    let reference: &str = reference.trim();
    let answer: Option<XrayInputAnswer> = self.search.answer_file(&Self::resolve_path(reference));
    let kept: Option<LevelSoundFileEntry> = self
      .lock_known()
      .get(reference)
      .copied()
      .filter(|kept| kept.answer == answer);
    // Read outside the lock so one file's read blocks no other reader; two racing reads of a file agree.
    let info: Option<WorldSoundInfo> = kept.map_or_else(
      || {
        let info: Option<WorldSoundInfo> = self.read_info(reference);

        self
          .lock_known()
          .insert(reference.to_owned(), LevelSoundFileEntry { answer, info });

        info
      },
      |kept| kept.info,
    );

    WorldSound::new(reference, info)
  }

  fn lock_known(&self) -> MutexGuard<'_, HashMap<String, LevelSoundFileEntry>> {
    // A panicked reader leaves the map whole: each entry is inserted complete.
    self.known.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn read_info(&self, reference: &str) -> Option<WorldSoundInfo> {
    let path: String = Self::resolve_path(reference);
    let bytes: Vec<u8> = match self.search.find(&path) {
      Ok(Some(asset)) => self
        .search
        .read_asset(&asset)
        .inspect_err(|error| log::warn!("The sound '{reference}' cannot be read: {error}"))
        .ok()?,
      Ok(None) => return None,
      Err(error) => {
        log::warn!("The sound '{reference}' is not a path the game reads: {error}");

        return None;
      }
    };
    let file: SoundFile = SoundFile::read_from_bytes(&bytes)
      .inspect_err(|error| log::warn!("The sound '{reference}' is not a sound the engine loads: {error}"))
      .ok()?;
    let parameters: XRaySoundParameters = file.metadata.get_parameters();

    Some(WorldSoundInfo {
      length: file.get_duration(),
      is_stereo: file.channels == 2,
      min_distance: parameters.min_distance,
      max_distance: parameters.max_distance,
      base_volume: parameters.base_volume,
    })
  }
}

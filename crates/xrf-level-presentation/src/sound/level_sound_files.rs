use xrf_definition::DefinitionIssues;
use xrf_error::XrfResult;
use xrf_sound::VorbisFile;
use xrf_sound_definition::{SoundDefinitions, SoundSettings};
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::{XrayInputAnswer, XraySearch};
use xrf_world::{WorldSound, WorldSoundInfo};

use crate::report::LevelPresentationReport;
use crate::sound::{LevelSoundFileCache, LevelSoundFileEntry};

/// Reader of a level's sound files for length, channels and settings, each read once per snapshot.
///
/// The settings come from the tree's definitions, or from the comments in the files of a tree that has none. Ogg files
/// are read whole, since their length is on the last page.
pub(crate) struct LevelSoundFiles<'a> {
  search: &'a XraySearch,
  /// Definitions and results, shared by every reader and carried to later snapshots.
  cache: &'a LevelSoundFileCache,
}

impl<'a> LevelSoundFiles<'a> {
  pub(crate) fn new(search: &'a XraySearch, cache: &'a LevelSoundFileCache) -> Self {
    Self { search, cache }
  }

  /// Returns the Ogg path under `$game_sounds$` for a sound reference.
  pub(crate) fn resolve_path(reference: &str) -> String {
    format!("sounds\\{}.ogg", reference.trim())
  }

  /// Returns the sound `reference` names, without info when missing or not loadable.
  ///
  /// A kept result is reused only when this snapshot finds the sound and the file beside it at the same source and
  /// revision.
  pub(crate) fn get(&self, reference: &str) -> WorldSound {
    let reference: &str = reference.trim();
    let answer: Option<XrayInputAnswer> = self.search.answer_file(&Self::resolve_path(reference));
    let sidecar: Option<XrayInputAnswer> = self
      .search
      .answer_file(&SoundDefinitions::format_sidecar_path(reference));
    let kept: Option<LevelSoundFileEntry> = self
      .cache
      .get(reference)
      .filter(|kept| kept.answer == answer && kept.sidecar == sidecar);
    // Read outside the cache's lock, so one read blocks no other; racing reads of a file give the same result.
    let entry: LevelSoundFileEntry = kept.unwrap_or_else(|| {
      let entry: LevelSoundFileEntry = LevelSoundFileEntry {
        answer,
        sidecar,
        info: self.read_info(reference),
      };

      self.cache.insert(reference, entry);

      entry
    });

    WorldSound::new(reference, entry.info)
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

    self
      .read_sound(reference, &bytes)
      .inspect_err(|error| log::warn!("The sound '{reference}' does not load: {error}"))
      .ok()
  }

  fn read_sound(&self, reference: &str, bytes: &[u8]) -> XrfResult<WorldSoundInfo> {
    let file: VorbisFile = VorbisFile::read_from_bytes(bytes)?;
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: XrfResult<SoundSettings> =
      self.cache.definitions.resolve(self.search, reference, &mut issues, || {
        Ok(XraySoundImport::read_ogg(bytes)?.settings)
      });

    LevelPresentationReport::sound_definition_issues(&issues);

    let settings: SoundSettings = settings?;

    Ok(WorldSoundInfo {
      length: file.get_duration(),
      is_stereo: file.channels == 2,
      min_distance: settings.min_distance,
      max_distance: settings.max_distance,
      base_volume: settings.volume,
    })
  }
}

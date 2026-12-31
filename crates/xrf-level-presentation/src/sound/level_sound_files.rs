use xrf_audio::SoundChannels;
use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_sound::SoundHeader;
use xrf_sound_definition::{SoundDefinitions, SoundPaths, SoundSettings};
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::{XrayAsset, XrayInputAnswer, XraySearch};
use xrf_world::{WorldSound, WorldSoundInfo};

use crate::report::LevelPresentationReport;
use crate::sound::{LevelSoundFileCache, LevelSoundFileEntry};

/// Reader of a level's sound files for length, channels and settings, each read once per snapshot.
///
/// The settings come from the tree's definitions, or from the comments in the files of a tree that has no rule. Files
/// are read whole, since the length of an Ogg is on its last page.
pub(crate) struct LevelSoundFiles<'a> {
  search: &'a XraySearch,
  /// Definitions and results, shared by every reader and carried to later snapshots.
  cache: &'a LevelSoundFileCache,
}

impl<'a> LevelSoundFiles<'a> {
  pub(crate) fn new(search: &'a XraySearch, cache: &'a LevelSoundFileCache) -> Self {
    Self { search, cache }
  }

  /// Returns the sound `reference` names, without info when missing or not loadable.
  ///
  /// A kept result is reused only when this snapshot finds the sound and the file beside it at the same source and
  /// revision.
  pub(crate) fn get(&self, reference: &str) -> WorldSound {
    let reference: &str = reference.trim();
    let answers: Option<Vec<XrayInputAnswer>> = SoundPaths::new(reference).ok().map(|paths| paths.answer(self.search));
    let sidecar: Option<XrayInputAnswer> = if SoundPaths::is_file(reference) {
      None
    } else {
      self
        .search
        .answer_file(&SoundDefinitions::format_sidecar_path(reference))
    };
    let kept: Option<LevelSoundFileEntry> = self
      .cache
      .get(reference)
      .filter(|kept| kept.answers == answers && kept.sidecar == sidecar);
    // Read outside the cache's lock, so one read blocks no other; racing reads of a file give the same result.
    let entry: LevelSoundFileEntry = kept.unwrap_or_else(|| {
      let entry: LevelSoundFileEntry = LevelSoundFileEntry {
        answers,
        sidecar,
        info: self
          .read_info(reference)
          .inspect_err(|error| log::warn!("The sound '{reference}' does not load: {error}"))
          .ok()
          .flatten(),
      };

      self.cache.insert(reference, entry.clone());

      entry
    });

    WorldSound::new(reference, entry.info)
  }

  /// Reads the sound, or `None` when the tree lacks it.
  fn read_info(&self, reference: &str) -> XrfResult<Option<WorldSoundInfo>> {
    let Some(asset) = SoundPaths::new(reference)?.find(self.search) else {
      return Ok(None);
    };
    let header: SoundHeader = SoundHeader::read_from_bytes(&self.search.read_asset(&asset)?)?;
    let channels: SoundChannels = SoundChannels::from_count(usize::from(header.channels))
      .ok_or_else(|| XrfError::invalid(format!("Sound has {} channels, not one or two", header.channels)))?;
    let settings: SoundSettings = self.read_settings(reference, &asset)?;

    Ok(Some(WorldSoundInfo {
      length: header.get_duration(),
      is_stereo: channels == SoundChannels::Stereo,
      min_distance: settings.min_distance,
      max_distance: settings.max_distance,
      base_volume: settings.volume,
    }))
  }

  /// Reads the settings of the sound `reference` names, which plays `asset`. One named by a full path has the defaults,
  /// as the definition that names it sets them.
  fn read_settings(&self, reference: &str, asset: &XrayAsset) -> XrfResult<SoundSettings> {
    if SoundPaths::is_file(reference) {
      return Ok(SoundSettings::default());
    }

    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: XrfResult<SoundSettings> =
      self.cache.definitions.resolve(self.search, reference, &mut issues, || {
        XraySoundImport::read_settings(self.search, asset)
      });

    LevelPresentationReport::sound_definition_issues(&issues);

    settings
  }
}

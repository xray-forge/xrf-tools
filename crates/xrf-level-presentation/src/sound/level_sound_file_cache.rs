use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer};
use xrf_error::XrfResult;
use xrf_level_source::LevelSource;
use xrf_sound_definition::SoundDefinitions;
use xrf_vfs::XraySearch;

use crate::report::LevelPresentationReport;
use crate::sound::LevelSoundFileEntry;

/// Definitions that give a level's sounds their settings, with what was read of each sound by them.
///
/// Every reader shares it. A change of the definitions makes a new one, so no result outlives them.
#[derive(Default)]
pub(crate) struct LevelSoundFileCache {
  pub definitions: SoundDefinitions,
  /// Results by reference.
  entries: Mutex<HashMap<String, LevelSoundFileEntry>>,
}

impl LevelSoundFileCache {
  /// Reads the definitions of the tree of `search`, for the level of `source`.
  ///
  /// With a failure they count as none, so the sounds keep the settings in their own files.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> Self {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let layer: XrfResult<DefinitionLayer> = SoundDefinitions::read_layer(search);
    let definitions: Option<SoundDefinitions> = layer
      .inspect_err(|error| LevelPresentationReport::unreadable_sound_definitions(source, error))
      .ok()
      .and_then(|layer| SoundDefinitions::read(&[layer], &mut issues));

    LevelPresentationReport::sound_definition_issues(&issues);

    let definitions: SoundDefinitions = definitions.unwrap_or_default();

    LevelPresentationReport::sound_settings(source, &definitions);

    Self {
      definitions,
      entries: Mutex::default(),
    }
  }

  /// Returns what is kept of the sound `reference` names, whatever its files answered then.
  pub(crate) fn get(&self, reference: &str) -> Option<LevelSoundFileEntry> {
    self.lock().get(reference).copied()
  }

  pub(crate) fn insert(&self, reference: &str, entry: LevelSoundFileEntry) {
    self.lock().insert(reference.to_owned(), entry);
  }

  fn lock(&self) -> MutexGuard<'_, HashMap<String, LevelSoundFileEntry>> {
    // A poisoned lock is safe to use: entries are inserted whole.
    self.entries.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

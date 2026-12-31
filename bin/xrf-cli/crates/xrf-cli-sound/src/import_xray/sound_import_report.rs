use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_sound_xray_import::ImportedSound;

use crate::import_xray::sound_import_finding::SoundImportFinding;

/// Report of `sound import-xray`. It names a sound as a rule does, by its path under `sounds` without the extension.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SoundImportReport {
  /// Sounds found in the input.
  pub(crate) checked: usize,
  /// Sounds that the rules are made for, which are written too unless only the definitions are.
  pub(crate) imported: usize,
  /// Presets that the rules share.
  pub(crate) presets: usize,
  /// Rules that give the imported sounds their settings.
  pub(crate) rules: usize,
  /// Definition files written.
  pub(crate) definitions: Vec<String>,
  /// Definition files for sounds that were at the destination and are not written now, which were removed.
  pub(crate) removed: Vec<String>,
  /// Sounds that were at the destination and are not written now. They stay, and the rules are not made for them.
  pub(crate) leftovers: Vec<String>,
  /// Imported sounds without settings of their own, which have the defaults.
  pub(crate) defaults: Vec<String>,
  /// Imported sounds by their type for the AI, which is not kept.
  pub(crate) game_types: BTreeMap<String, Vec<String>>,
  /// Quality that the SDK encodes each imported sound with, which is not kept.
  pub(crate) qualities: BTreeMap<String, f32>,
  /// Sounds that were not imported, and directories that could not be read.
  pub(crate) findings: Vec<SoundImportFinding>,
}

impl SoundImportReport {
  /// Adds an imported sound with what its settings do not hold.
  pub(crate) fn push(&mut self, name: String, sound: ImportedSound) {
    self.imported += 1;

    if sound.is_default {
      self.defaults.push(name.clone());
    }

    if let Some(quality) = sound.quality {
      self.qualities.insert(name.clone(), quality);
    }

    if let Some(game_type) = sound.game_type {
      self.game_types.entry(game_type).or_default().push(name);
    }
  }
}

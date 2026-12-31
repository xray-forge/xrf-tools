use xrf_collections::BTreeMap;

use crate::sound::sound_definition_import::SoundDefinitionImport;

/// Definitions that others refer to, gathered while the imports write them.
#[derive(Clone, Debug, Default)]
pub(crate) struct ImportedReferences {
  /// Field and definition of each reference, by entity.
  references: BTreeMap<String, Vec<(&'static str, String)>>,
  /// Sounds that weapons and items play.
  pub(crate) sounds: SoundDefinitionImport,
}

impl ImportedReferences {
  /// Creates references of nothing yet, where weapons and items play `sounds`.
  pub(crate) fn new(sounds: SoundDefinitionImport) -> Self {
    Self {
      references: BTreeMap::new(),
      sounds,
    }
  }

  /// Has the field `field` of `entity` name `definition`.
  pub(crate) fn add(&mut self, entity: &str, field: &'static str, definition: &str) {
    self
      .references
      .entry(String::from(entity))
      .or_default()
      .push((field, String::from(definition)));
  }

  /// Returns the field and definition of each reference of `entity`, in the order added.
  pub(crate) fn get(&self, entity: &str) -> &[(&'static str, String)] {
    self.references.get(entity).map_or(&[], Vec::as_slice)
  }
}

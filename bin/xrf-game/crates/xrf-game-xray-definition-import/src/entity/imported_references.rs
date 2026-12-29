use xrf_collections::BTreeMap;

/// Definitions that each entity refers to, gathered while the other imports write them.
#[derive(Clone, Debug, Default)]
pub(crate) struct ImportedReferences {
  /// Field and definition of each reference, by entity.
  references: BTreeMap<String, Vec<(&'static str, String)>>,
}

impl ImportedReferences {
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

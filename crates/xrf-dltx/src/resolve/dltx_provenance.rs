use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::resolve::dltx_field_origin::DltxFieldOrigin;

/// Origins of the resolved fields, by section.
#[derive(Debug, Default)]
pub(crate) struct DltxProvenance {
  origins: BTreeMap<Arc<str>, BTreeMap<Arc<str>, DltxFieldOrigin>>,
}

impl DltxProvenance {
  /// Records the origin of every field of one resolved section, replacing any earlier record.
  pub(crate) fn record_section(&mut self, section: Arc<str>, origins: BTreeMap<Arc<str>, DltxFieldOrigin>) {
    self.origins.insert(section, origins);
  }

  /// Removes a section that was deleted after everything resolved.
  pub(crate) fn forget_section(&mut self, section: &str) {
    self.origins.remove(section);
  }

  /// Iterates over the sections with their field origins, sections and keys in name order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = (&Arc<str>, &BTreeMap<Arc<str>, DltxFieldOrigin>)> {
    self.origins.iter()
  }

  /// Returns the origin of one field.
  #[cfg(test)]
  pub(crate) fn get(&self, section: &str, key: &str) -> Option<&DltxFieldOrigin> {
    self.origins.get(section).and_then(|fields| fields.get(key))
  }

  /// Returns every field a mod file set, as `(section, key)`.
  #[cfg(test)]
  pub(crate) fn list_patched_fields(&self) -> Vec<(&str, &str)> {
    self
      .origins
      .iter()
      .flat_map(|(section, fields)| {
        fields
          .iter()
          .filter(|(_, origin)| origin.is_from_mod_file())
          .map(|(key, _)| (&**section, &**key))
      })
      .collect()
  }
}

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::resolve::dltx_field_origin::DltxFieldOrigin;

/// Which file won each resolved field.
#[derive(Debug, Default)]
pub(crate) struct DltxProvenance {
  origins: BTreeMap<Arc<str>, BTreeMap<Arc<str>, DltxFieldOrigin>>,
}

impl DltxProvenance {
  /// Records where every field of one resolved section came from, replacing any earlier answer for it.
  pub(crate) fn record_section(&mut self, section: Arc<str>, origins: BTreeMap<Arc<str>, DltxFieldOrigin>) {
    self.origins.insert(section, origins);
  }

  /// Drops a whole section, for one deleted after everything resolved.
  pub(crate) fn forget_section(&mut self, section: &str) {
    self.origins.remove(section);
  }

  /// Every section's fields with where each came from, sections and keys in name order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = (&Arc<str>, &BTreeMap<Arc<str>, DltxFieldOrigin>)> {
    self.origins.iter()
  }

  /// Where one field came from.
  #[cfg(test)]
  pub(crate) fn get(&self, section: &str, key: &str) -> Option<&DltxFieldOrigin> {
    self.origins.get(section).and_then(|fields| fields.get(key))
  }

  /// Every field a mod file is responsible for, as `(section, key)`.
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

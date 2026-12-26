use xrf_collections::indexmap::map::OccupiedEntry;

use crate::ltx::Section;

/// Occupied section entry of an `Ltx`.
pub struct SectionOccupiedEntry<'a> {
  pub(super) inner: OccupiedEntry<'a, String, Section>,
}

impl<'a> SectionOccupiedEntry<'a> {
  /// Returns the section this entry holds.
  pub fn into_mut(self) -> &'a mut Section {
    self.inner.into_mut()
  }

  /// Replaces the section this entry holds, keeping its position.
  pub fn append(&mut self, props: Section) {
    self.inner.insert(props);
  }
}

use xrf_collections::indexmap::map::VacantEntry;

use crate::ltx::Section;

/// Vacant section entry of an `Ltx`.
pub struct SectionVacantEntry<'a> {
  pub(super) inner: VacantEntry<'a, String, Section>,
}

impl<'a> SectionVacantEntry<'a> {
  /// Inserts a section and returns it.
  pub fn insert(self, value: Section) -> &'a mut Section {
    self.inner.insert(value)
  }
}

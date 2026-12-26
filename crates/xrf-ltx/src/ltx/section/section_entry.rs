use xrf_collections::indexmap::map::Entry;

use crate::ltx::section::{Section, SectionOccupiedEntry, SectionVacantEntry};

/// Vacant or occupied section entry of an `Ltx`.
pub enum SectionEntry<'a> {
  Vacant(SectionVacantEntry<'a>),
  Occupied(SectionOccupiedEntry<'a>),
}

impl<'a> SectionEntry<'a> {
  /// Returns the section of the entry, inserting `properties` when it is vacant.
  pub fn or_insert(self, properties: Section) -> &'a mut Section {
    match self {
      Self::Occupied(entry) => entry.into_mut(),
      Self::Vacant(entry) => entry.insert(properties),
    }
  }

  /// Returns the section of the entry, inserting the result of `default` when it is vacant.
  pub fn or_insert_with<F: FnOnce() -> Section>(self, default: F) -> &'a mut Section {
    match self {
      Self::Occupied(entry) => entry.into_mut(),
      Self::Vacant(entry) => entry.insert(default()),
    }
  }
}

impl<'a> From<Entry<'a, String, Section>> for SectionEntry<'a> {
  fn from(entry: Entry<'a, String, Section>) -> Self {
    match entry {
      Entry::Occupied(inner) => Self::Occupied(SectionOccupiedEntry { inner }),
      Entry::Vacant(inner) => Self::Vacant(SectionVacantEntry { inner }),
    }
  }
}

use crate::binding::LtxSectionRead;

/// Source an imported record reads its sections from, by name.
///
/// Implemented by [`crate::Ltx`], a whole config, and [`crate::LtxRecord`], one section of a record file.
pub trait LtxRead {
  /// Section type fields are read from.
  type Section: LtxSectionRead;

  /// Returns the section named `name`, if there is one; an empty name is the root section.
  fn section(&self, name: &str) -> Option<&Self::Section>;

  fn has_section(&self, name: &str) -> bool {
    self.section(name).is_some()
  }
}

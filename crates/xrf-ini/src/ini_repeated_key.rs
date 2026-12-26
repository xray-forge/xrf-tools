/// Handling of a key set a second time in one section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IniRepeatedKey {
  /// Fail the read.
  Refused,
  /// Replace the earlier value with the later one, as `CInifile::Load` does (`insert_item`).
  ///
  /// [`crate::IniFile::get_overridden`] lists the dropped values.
  LastValueKept,
}

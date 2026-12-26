/// Result of looking for archive volumes directly in a declared directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VolumeScan {
  /// The directory holds at least one volume.
  Present,
  /// The directory holds no volume.
  Absent,
  /// The directory could not be listed, so its content is unknown.
  Unreadable,
}

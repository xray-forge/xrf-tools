/// What listing a declared directory said about the archive volumes it holds directly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VolumeScan {
  /// The listing named at least one volume.
  Present,
  /// The listing succeeded and named none.
  Absent,
  /// The directory could not be listed, so what it holds is unknown.
  Unreadable,
}

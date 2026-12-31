/// Kind of a creature's crossing at the border of a volume.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VolumeEventKind {
  /// It came inside: walked, was moved there, or came online there.
  Entered,
  /// It is no longer inside: it walked out, was moved, went offline or is gone.
  Exited,
}

/// Animation of a glTF file that a clip is read from.
pub(crate) struct ClipFrames {
  /// Index of the animation in the file.
  pub(crate) animation: usize,
  /// Number of frames, none for one that is refused and is not played.
  pub(crate) count: u32,
}

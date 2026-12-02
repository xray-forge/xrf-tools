/// UI overlay texture pixels as the host set them, kept on the CPU to recreate the texture after GPU loss, since hosts
/// send pixels once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UiOverlayImage {
  pub width: u32,
  pub height: u32,
  /// Eight-bit premultiplied display-encoded RGBA, row by row.
  pub pixels: Vec<u8>,
  pub is_nearest: bool,
}

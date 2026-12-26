/// Presented frame of a viewport: 8-bit RGBA, rows top to bottom.
#[derive(Clone, Debug)]
pub struct RenderCapture {
  pub width: u32,
  pub height: u32,
  pub pixels: Vec<u8>,
  /// Number of the viewport's frame, counted from its first.
  pub frame: u64,
}

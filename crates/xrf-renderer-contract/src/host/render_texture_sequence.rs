/// Textures that a slot shows in turn, each for the same time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderTextureSequence {
  /// Time each frame is shown, in whole milliseconds.
  pub frame_ms: u32,
  /// Whether it plays forward, then back, showing each end frame twice in a row; otherwise it loops.
  pub is_ping_pong: bool,
  /// Texture references in order; a frame may repeat.
  pub frames: Vec<String>,
}

use xrf_math::glam::Vec3;

/// Glow of a striking bolt this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderThunderboltGlow {
  /// Position in renderer space.
  pub position: Vec3,
  /// Half its width and half its height, in metres.
  pub extent: [f32; 2],
  /// Multiplier of its colour and alpha.
  pub opacity: f32,
}

/// Glow of a lens flare drawn over the frame (`CLensFlareDescriptor::SFlare`).
///
/// It is either a flare on the line from the sun through the screen's centre, or the gradient around the sun.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderFlare {
  /// Texture reference.
  pub texture: String,
  /// Half its side, as a share of the distance it is drawn at.
  pub radius: f32,
  pub opacity: f32,
  /// Position along the line: 1 at the sun, 0 at the screen's centre. The gradient is always at the sun.
  pub position: f32,
}

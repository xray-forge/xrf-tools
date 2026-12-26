/// Effect of one ray model face on a light ray.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ShadowFace {
  None,
  Opaque,
  /// Dims by alpha; holds the index among the alpha faces.
  AlphaTested(u32),
}

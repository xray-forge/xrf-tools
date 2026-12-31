/// Use of a texture on a level surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextureStreamingUse {
  pub slot: u32,
  /// Number of times it repeats across the surface's base coordinate.
  pub tiling: f32,
}

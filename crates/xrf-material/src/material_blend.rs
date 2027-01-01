/// Use of a surface's alpha, and how the surface is laid over what is behind it.
///
/// A `cutoff` is the alpha, in `[0, 1]`, below which a texel is not drawn at all.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum MaterialBlend {
  /// Every texel is drawn, and its alpha is ignored.
  #[default]
  Opaque,
  /// The texels that are left are drawn opaque.
  Masked { cutoff: f32 },
  /// Laid over the scene by its alpha.
  Alpha { cutoff: f32 },
  /// Added to the scene, as a glow is: whole, or by its alpha when `is_weighted`.
  Additive { cutoff: f32, is_weighted: bool },
  /// Multiplied into the scene, as a stain is; `is_doubled` leaves the scene unchanged at mid grey instead of white.
  Multiply { is_doubled: bool },
}

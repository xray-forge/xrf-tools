/// Options of one frame's sun draw.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunDraw {
  /// Whether the traced shadow is used instead of the cascades.
  pub is_traced: bool,
  /// Whether the specular is split into the specular target, the pass's third.
  pub is_split: bool,
  /// Whether a pixel where two cascades meet reads one of them, picked by dither, in place of a blend of both.
  pub is_dithered: bool,
  /// Reach of the cascades' filter, in texels each way.
  pub filter_reach: u32,
}

use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::StaticGBufferPart;

/// One of a frame's two G-buffer draws.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StaticGBufferPhase {
  /// Draws what last frame's depth does not hide into a cleared G-buffer, with the impostors, which occlusion never
  /// sets aside.
  First,
  /// Draws the rest that the first draw does not hide.
  Late,
}

impl StaticGBufferPhase {
  /// Lists its passes in order, by their timing names.
  pub(crate) fn list_passes(self) -> &'static [(&'static str, StaticGBufferPart)] {
    match self {
      Self::First => &[
        ("g-buffer depth", StaticGBufferPart::Depth),
        ("g-buffer", StaticGBufferPart::Shading),
        ("impostors", StaticGBufferPart::Impostors),
      ],
      Self::Late => &[
        ("late g-buffer depth", StaticGBufferPart::Depth),
        ("late g-buffer", StaticGBufferPart::Shading),
      ],
    }
  }
}

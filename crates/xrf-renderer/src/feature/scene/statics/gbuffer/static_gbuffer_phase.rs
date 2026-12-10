use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::StaticGBufferPart;

/// Which of a frame's two G-buffer draws one is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StaticGBufferPhase {
  /// What last frame's depth does not hide, into a cleared G-buffer, with the impostors, which no occlusion sets aside.
  First,
  /// What the first draw does not hide of the rest.
  Late,
}

impl StaticGBufferPhase {
  /// The passes it is drawn by, in order, by the names the frame times them by.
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

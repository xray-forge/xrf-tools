/// Part of a G-buffer draw, a raster pass of its own so the frame times it apart.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum StaticGBufferPart {
  /// Depth of the cut-out surfaces, and of the opaque ones in a depth pass, before their shading.
  #[default]
  Depth,
  /// Shading of every surface into the G-buffer, against the depth already drawn.
  Shading,
  /// Impostors, in the frame's first draw, since occlusion never sets one aside.
  Impostors,
}

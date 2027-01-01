/// Use of a diffuse's alpha on a surface that is not opaque, for its rebuild (`DecodedTexture::rebuild_diffuse`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DiffuseAlpha {
  /// Tested against the surface's reference, so a one-bit outline is smoothed.
  CutOut,
  /// Weights the colour over the scene, so it stays as shipped.
  Blended,
}

impl DiffuseAlpha {
  /// Returns the cache bucket of the diffuses rebuilt for it.
  pub(crate) const fn get_bucket(self) -> &'static str {
    match self {
      Self::CutOut => "cut-out",
      Self::Blended => "blended",
    }
  }
}

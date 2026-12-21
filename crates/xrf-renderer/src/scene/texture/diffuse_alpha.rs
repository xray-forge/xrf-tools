/// What a diffuse's alpha does where its surface is not opaque, which decides how its file is rebuilt
/// (`DecodedTexture::rebuild_diffuse`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DiffuseAlpha {
  /// Tested against the surface's reference: a one-bit outline is smoothed.
  CutOut,
  /// Weighs the colour laid over the scene, so it stays as its artist drew it.
  Blended,
}

impl DiffuseAlpha {
  /// The bucket the renderer's cache keeps diffuses rebuilt for it in.
  pub(crate) const fn get_bucket(self) -> &'static str {
    match self {
      Self::CutOut => "cut-out",
      Self::Blended => "blended",
    }
  }
}

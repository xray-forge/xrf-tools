/// The ambient occlusion's stages, in the order a frame draws them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AmbientOcclusionStage {
  /// The search, into the first target.
  Search,
  /// The denoise across, into the second.
  DenoiseHorizontal,
  /// The denoise down, back into the first, which combine reads.
  DenoiseVertical,
}

impl AmbientOcclusionStage {
  pub(crate) const ALL: [Self; 3] = [Self::Search, Self::DenoiseHorizontal, Self::DenoiseVertical];

  /// The stage's pass, as the frame graph names it.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Search => "ambient occlusion",
      Self::DenoiseHorizontal => "occlusion denoise",
      Self::DenoiseVertical => "occlusion denoise back",
    }
  }

  /// The occlusion target the stage reads (the other than it draws into) and the one it draws into.
  pub(crate) const fn get_targets(self) -> (usize, usize) {
    match self {
      Self::Search | Self::DenoiseVertical => (0, 0),
      Self::DenoiseHorizontal => (1, 1),
    }
  }
}

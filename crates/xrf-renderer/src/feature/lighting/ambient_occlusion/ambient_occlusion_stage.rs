/// Stages of the ambient occlusion, in draw order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AmbientOcclusionStage {
  /// Search into the first target.
  Search,
  /// Denoise across, into the second target.
  DenoiseHorizontal,
  /// Denoise down, back into the first target, which combine reads.
  DenoiseVertical,
}

impl AmbientOcclusionStage {
  pub(crate) const ALL: [Self; 3] = [Self::Search, Self::DenoiseHorizontal, Self::DenoiseVertical];

  /// Returns the stage's pass name in the frame graph.
  pub(crate) const fn get_name(self) -> &'static str {
    match self {
      Self::Search => "ambient occlusion",
      Self::DenoiseHorizontal => "occlusion denoise",
      Self::DenoiseVertical => "occlusion denoise back",
    }
  }

  /// Returns the index of the occlusion target the stage draws into, twice; a denoise reads the other target.
  pub(crate) const fn get_targets(self) -> (usize, usize) {
    match self {
      Self::Search | Self::DenoiseVertical => (0, 0),
      Self::DenoiseHorizontal => (1, 1),
    }
  }
}

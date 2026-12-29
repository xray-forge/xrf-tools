use crate::lighting::sun::sun_cascade::SunCascade;

/// Way the still casters and trees of a cascade due this frame are drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CascadeDraw {
  /// Draws the still casters into its map and the trees into its foliage layer, while no static layer is kept.
  Full,
  /// Draws the still casters into its static layer and the trees into its foliage layer.
  Static,
  /// Draws the trees into its foliage layer, at its static layer's fit.
  Swaying,
  /// Draws the trees over a run of its foliage layer's rows, so a sway redraw spreads over frames.
  ///
  /// The run goes from the first slice of `SWEEP_SLICES` to before the last.
  Banded(u32, u32),
}

impl CascadeDraw {
  /// Returns the fit it is drawn at: its static layer's for the trees alone, else the cascade's `current` one.
  pub(crate) fn get_fit(self, current: SunCascade, static_fit: SunCascade) -> SunCascade {
    match self {
      Self::Swaying | Self::Banded(..) => static_fit,
      Self::Full | Self::Static => current,
    }
  }
}

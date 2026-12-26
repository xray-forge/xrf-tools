use crate::lighting::sun::sun_cascade::SunCascade;

/// Way a cascade due this frame is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CascadeDraw {
  /// Draws every caster into its map, while the trees stand still.
  Full,
  /// Draws the still casters into its static layer, copies that into its map, and draws the trees over.
  Static,
  /// Copies its static layer into its map and draws the trees over.
  Swaying,
  /// Copies its kept layer, with the trees as last drawn, into its map and draws its dynamic casters over.
  Cached,
  /// Draws the trees over a run of its rows, restored from its static layer, so a sway redraw spreads over frames.
  ///
  /// The run goes from the first slice of `SWEEP_SLICES` to before the last. It is drawn into the kept layer where
  /// dynamic casters land, then copied into the map under them, and straight into the map elsewhere.
  Banded(u32, u32),
}

impl CascadeDraw {
  /// Returns the fit it is drawn at: the cascade's `current` one for a static or whole draw, its static layer's for the
  /// trees over it, and the last drawn one for a kept layer's copy.
  pub(crate) fn get_fit(self, current: SunCascade, static_fit: SunCascade, drawn: SunCascade) -> SunCascade {
    match self {
      Self::Swaying | Self::Banded(..) => static_fit,
      Self::Cached => drawn,
      Self::Full | Self::Static => current,
    }
  }
}

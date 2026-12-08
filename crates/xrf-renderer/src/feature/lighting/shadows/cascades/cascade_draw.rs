use crate::lighting::sun::sun_cascade::SunCascade;

/// How a cascade due this frame is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CascadeDraw {
  /// Every caster into its map: while the trees stand still.
  Full,
  /// What stands still into its static layer, copied into its map, the trees over it.
  Static,
  /// Its static layer copied into its map, the trees over it.
  Swaying,
  /// Its kept layer copied into its map, its dynamic casters over it: the trees as last drawn, waiting their turn.
  Cached,
  /// A run of its rows, from the first slice of `SWEEP_SLICES` to before the last: its static layer's rows restored,
  /// the trees over them, so a sway redraw spreads over the frames of its interval. Into its kept layer where dynamic
  /// casters land, copied into its map under them; else its map.
  Banded(u32, u32),
}

impl CascadeDraw {
  /// The fit it is drawn at: the cascade's own (`current`) for a new static layer or a whole draw, the fit its static
  /// layer was drawn at for the trees over it, and the fit its kept layer was last drawn at (`drawn`) for that copied.
  pub(crate) fn get_fit(self, current: SunCascade, static_fit: SunCascade, drawn: SunCascade) -> SunCascade {
    match self {
      Self::Swaying | Self::Banded(..) => static_fit,
      Self::Cached => drawn,
      Self::Full | Self::Static => current,
    }
  }
}

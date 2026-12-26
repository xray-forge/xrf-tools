use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;

/// Inputs that decide the draw of a cascade keeping a static layer this frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeSplitState {
  /// Whether dynamic casters land in it this frame.
  pub has_moving: bool,
  /// Whether dynamic casters were drawn into it last time, which a draw without them must clear.
  pub has_drawn_moving: bool,
  /// Whether it keeps a layer with its trees as last drawn, for its dynamic casters to be drawn over.
  pub is_kept: bool,
  /// Whether its map still shows its dynamic casters where they stand.
  pub is_dynamic_current: bool,
  /// Whether its static layer still holds at the cascade's fit with nothing changed under it.
  pub is_held: bool,
  /// Whether still casters changed under its static layer since it was drawn.
  pub is_changed: bool,
  /// Whether its trees must be drawn again whatever their sway: it was never drawn, its static layer is not held or was
  /// replaced, or the camera left the view their shadows were kept for.
  pub is_stale: bool,
  /// Whether the trees' sway since its last draw shows at its texels.
  pub is_swayed: bool,
  /// Next slice of the sway sweep under way.
  pub sweep: Option<u32>,
  /// Slices due by this frame, of the sweep under way or of one starting now.
  pub due: u32,
}

impl CascadeSplitState {
  /// Returns the draw the cascade asks for this frame and whether it must be drawn at once, or `None` when nothing is
  /// due.
  ///
  /// A sway-only redraw sweeps the slices its interval reached, always at once, since the sweep paces itself. Where
  /// dynamic casters land over a kept layer, a change of them redraws them over it at once. A stale static layer waits
  /// its turn, unless still casters changed under it: that is drawn at once, so nothing added pops in late.
  pub(crate) fn choose(&self) -> Option<(CascadeDraw, bool)> {
    let is_composed: bool = self.has_moving && self.is_kept;
    let has_moved: bool = self.has_moving || self.has_drawn_moving;
    let first: u32 = self.sweep.unwrap_or(0);

    if !self.is_stale && (self.sweep.is_some() || self.is_swayed) && (is_composed || !has_moved) && self.due > first {
      return Some((CascadeDraw::Banded(first, self.due), true));
    }

    if is_composed && !self.is_stale {
      return (!self.is_dynamic_current).then_some((CascadeDraw::Cached, true));
    }

    if !(self.is_stale || has_moved) {
      return None;
    }

    let draw: CascadeDraw = if self.is_held {
      CascadeDraw::Swaying
    } else {
      CascadeDraw::Static
    };

    Some((draw, self.is_changed || (has_moved && !is_composed)))
  }

  /// Returns whether, while its draw waits, its kept layer is copied into its map with the changed dynamic casters over
  /// it.
  pub(crate) fn is_cached_while_waiting(&self) -> bool {
    self.has_moving && self.is_kept && !self.is_dynamic_current
  }
}

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;

/// Inputs that decide what a cascade keeping a static layer draws this frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeSplitState {
  /// Whether dynamic casters land in it this frame.
  pub has_moving: bool,
  /// Whether its map holds dynamic casters, which must be cleared once none lands in it.
  pub has_drawn_moving: bool,
  /// Whether the static layer its map was drawn over is held, for its dynamic casters to be drawn over it again.
  pub has_shown_static: bool,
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
  /// Returns the draw of its still casters and trees the cascade asks for this frame and whether it must be drawn at
  /// once, or `None` when nothing is due.
  ///
  /// A sway-only redraw sweeps the slices its interval reached, always at once, since the sweep paces itself. A stale
  /// static layer waits its turn, unless still casters changed under it: that is drawn at once, so nothing added pops in
  /// late.
  pub(crate) fn choose(&self) -> Option<(CascadeDraw, bool)> {
    if !self.is_stale {
      let first: u32 = self.sweep.unwrap_or(0);
      let is_swept: bool = (self.sweep.is_some() || self.is_swayed) && self.due > first;

      return is_swept.then_some((CascadeDraw::Banded(first, self.due), true));
    }

    let draw: CascadeDraw = if self.is_held {
      CascadeDraw::Swaying
    } else {
      CascadeDraw::Static
    };

    Some((draw, self.is_changed || (self.has_moved() && !self.has_shown_static)))
  }

  /// Returns whether its dynamic casters changed and can be drawn over the static layer its map shows, whatever its own
  /// draw does.
  pub(crate) fn is_dynamic_due(&self) -> bool {
    self.has_moved() && self.has_shown_static && !self.is_dynamic_current
  }

  /// Returns whether dynamic casters land in its map or are held by it.
  fn has_moved(&self) -> bool {
    self.has_moving || self.has_drawn_moving
  }
}

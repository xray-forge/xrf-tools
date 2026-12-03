use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::level_shadows::BANDED_FROM;

/// What a cascade keeping a static layer is due by this frame, as read off the cascade and the frame: the whole of the
/// choice of its draw, apart from the maps it draws into.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeSplitState {
  pub index: usize,
  /// Dynamic casters land in it this frame.
  pub has_moving: bool,
  /// Dynamic casters were drawn into it last time, which a draw without them must clear.
  pub has_drawn_moving: bool,
  /// It keeps a layer of its trees as last drawn, which its dynamic casters are drawn over between their redraws.
  pub is_kept: bool,
  /// Its map still shows its dynamic casters as they stand: none changed where it reaches since its last draw of them.
  pub is_dynamic_current: bool,
  /// Its static layer still holds at the cascade's fit, nothing having changed under it.
  pub is_held: bool,
  /// What stands still changed under its static layer since that was drawn.
  pub is_changed: bool,
  /// Its trees must be drawn again whatever their sway: never drawn, its static layer not held or swapped for the one
  /// drawn ahead, or the camera left where their shadows were kept.
  pub is_stale: bool,
  /// The trees' sway shows in it at its texels since it was drawn.
  pub is_swayed: bool,
  /// The band a sweep of the trees' sway under way draws next.
  pub sweep: Option<u32>,
}

impl CascadeSplitState {
  /// The draw the cascade asks for this frame and whether it is drawn at once whatever its stagger; none where nothing
  /// is due. A sway-only redraw goes band by band, into its kept layer where dynamic casters land and its map where
  /// none were drawn, the near cascades' bands at once so the sweep keeps the sway's rate. One dynamic casters land in
  /// draws them over its kept layer whenever they changed; its stale static layer waits its turn as one without them
  /// would, unless what stands still changed under it, which its kept layer still shows.
  pub(crate) fn choose(&self) -> Option<(CascadeDraw, bool)> {
    let is_composed: bool = self.has_moving && self.is_kept;
    let has_moved: bool = self.has_moving || self.has_drawn_moving;

    if !self.is_stale && (self.sweep.is_some() || self.is_swayed) && (is_composed || !has_moved) {
      return Some((CascadeDraw::Banded(self.sweep.unwrap_or(0)), self.index < BANDED_FROM));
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
    let is_urgent: bool = if is_composed { self.is_changed } else { has_moved };

    Some((draw, is_urgent))
  }

  /// Whether, while its draw waits its turn, its kept layer is copied into its map with its dynamic casters over it at
  /// the fit it was drawn at: they land in it and changed since its map last showed them.
  pub(crate) fn is_cached_while_waiting(&self) -> bool {
    self.has_moving && self.is_kept && !self.is_dynamic_current
  }
}

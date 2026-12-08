use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;

/// What a cascade keeping a static layer is due by this frame, as read off the cascade and the frame: the whole of the
/// choice of its draw, apart from the maps it draws into.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CascadeSplitState {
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
  /// The slice a sweep of the trees' sway under way draws next.
  pub sweep: Option<u32>,
  /// The slices of the sweep due by this frame: of the one under way, else of one starting now.
  pub due: u32,
}

impl CascadeSplitState {
  /// The draw the cascade asks for this frame and whether it is drawn at once whatever its stagger; none where nothing
  /// is due. A sway-only redraw sweeps its rows into its kept layer where dynamic casters land and its map where none
  /// were drawn, the slices its interval reached at once: the sweep's pace is its throttle. One dynamic casters land
  /// in draws them over its kept layer whenever they changed; its stale static layer waits its turn as one without
  /// them would, unless what stands still changed under it, which is drawn at once so nothing added pops in late.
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

  /// Whether, while its draw waits its turn, its kept layer is copied into its map with its dynamic casters over it at
  /// the fit it was drawn at: they land in it and changed since its map last showed them.
  pub(crate) fn is_cached_while_waiting(&self) -> bool {
    self.has_moving && self.is_kept && !self.is_dynamic_current
  }
}

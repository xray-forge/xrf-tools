use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::cascade_stray::CascadeStray;
use crate::feature::lighting::shadows::cascades::received_views::ReceivedViews;
use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::level_shadows::{BANDS, RENEW_AHEAD, SWEEP_SLICES};
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;

/// One cascade of a level's sun shadow: its fit, its view, the state of its map, and its static layers while it keeps
/// any.
pub(crate) struct ShadowCascadeView {
  pub cascade: SunCascade,
  pub view: ViewBinding,
  /// View of its dynamic casters over its whole map, at the fit that holds.
  pub dynamic_view: ViewBinding,
  /// Fit version and scene contents when its map was last drawn; `None` before the first draw.
  pub drawn: Option<(u64, usize)>,
  /// Level time its map was last drawn at.
  pub drawn_at: LevelTime,
  /// Fit its map was last drawn at; straying too far from it redraws the map at once.
  pub drawn_fit: SunCascade,
  /// Level time its translucent layer was last drawn at; `None` when it is not at `drawn_fit`, or lacks this frame's
  /// casters.
  pub drawn_translucent: Option<LevelTime>,
  /// Stray of its fit from `drawn_fit`, which predicts that redraw.
  pub stray: CascadeStray,
  /// Turn of the cascade at the draws it wants.
  pub turn: TimeSliceTurn,
  /// Whether its map holds opaque dynamic casters (movable objects) where they stood when drawn; it is drawn again once
  /// none lands in it, so none stays behind.
  pub has_drawn_moving: bool,
  /// Movable changes of the scene and kinds of opaque dynamic casters at their last draw over its static layer; `None`
  /// when it drew none.
  ///
  /// They are drawn again over the static layer once either changes.
  pub drawn_dynamic: Option<(usize, Vec<DrawableKind>)>,
  /// Views its trees were last drawn for, when they were drawn only near the camera's view, as in a swaying cascade.
  pub received: Option<ReceivedViews>,
  /// Level time a sweep of the trees' sway started at and its next slice, while one runs.
  pub sway_sweep: Option<(LevelTime, u32)>,
  /// Static layer its next draw uses, the scene contents that was drawn at, `None` before that or once stale, and its
  /// fit.
  pub static_layer: u32,
  pub drawn_static: Option<usize>,
  pub static_fit: SunCascade,
  /// Static layer its map was last drawn over, held unchanged for its dynamic casters to be drawn over it again; `None`
  /// when the map was drawn whole.
  pub shown_static: Option<u32>,
  /// Next static layer, while it is drawn ahead, with the view of its bands.
  pub prefetch: Option<ShadowPrefetch>,
  pub band: Option<ViewBinding>,
}

impl ShadowCascadeView {
  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout, index: usize) -> Self {
    Self {
      cascade: SunCascade::default(),
      view: ViewBinding::new(device, view_layout),
      dynamic_view: ViewBinding::new(device, view_layout),
      drawn: None,
      drawn_at: LevelTime::default(),
      drawn_fit: SunCascade::default(),
      drawn_translucent: None,
      stray: CascadeStray::default(),
      turn: TimeSliceTurn::default(),
      has_drawn_moving: false,
      drawn_dynamic: None,
      received: None,
      sway_sweep: None,
      static_layer: index as u32,
      drawn_static: None,
      static_fit: SunCascade::default(),
      shown_static: None,
      prefetch: None,
      band: None,
    }
  }

  /// Records this frame's `draw` at `fit`, with the scene's `contents` and the sway's `time`.
  pub(crate) fn note_drawn(&mut self, draw: CascadeDraw, fit: SunCascade, contents: usize, time: LevelTime) {
    self.drawn = Some((fit.version, contents));

    match draw {
      // A sweep's interval runs from its start, once its last slice is drawn.
      CascadeDraw::Banded(_, last) => {
        let started: LevelTime = self.sway_sweep.map_or(time, |(started, _)| started);

        self.sway_sweep = (last < SWEEP_SLICES).then_some((started, last));

        if self.sway_sweep.is_none() {
          self.drawn_at = started;
        }
      }
      CascadeDraw::Full | CascadeDraw::Static | CascadeDraw::Swaying => {
        self.drawn_at = time;
        self.sway_sweep = None;
      }
    }

    if self.drawn_fit.version != fit.version {
      self.stray = CascadeStray::default();
      self.drawn_translucent = None;
    }

    self.drawn_fit = fit;

    match draw {
      CascadeDraw::Full => {
        self.shown_static = None;
        self.has_drawn_moving = false;
        self.drawn_dynamic = None;
      }
      CascadeDraw::Static => {
        self.drawn_static = Some(contents);
        self.static_fit = fit;
        self.prefetch = None;
      }
      CascadeDraw::Swaying | CascadeDraw::Banded(..) => {}
    }
  }

  /// Returns whether its map must be composed again beside `draw`, whose static layer it does not show yet.
  pub(crate) fn is_composed_by(&self, draw: CascadeDraw) -> bool {
    match draw {
      CascadeDraw::Static => true,
      CascadeDraw::Swaying => self.shown_static != Some(self.static_layer),
      CascadeDraw::Full | CascadeDraw::Banded(..) => false,
    }
  }

  /// Records that its map was composed: `static_layer` copied in, with the dynamic casters of `kinds` drawn over it as
  /// the scene's movable changes (`contents`) had them.
  pub(crate) fn note_composed(&mut self, static_layer: u32, contents: usize, kinds: Vec<DrawableKind>) {
    self.shown_static = Some(static_layer);
    self.has_drawn_moving = !kinds.is_empty();
    self.drawn_dynamic = self.has_drawn_moving.then_some((contents, kinds));
  }

  /// Follows its fit's stray from `drawn_fit` once a frame and returns the frames its map still holds, when that is
  /// within `RENEW_AHEAD` and no static layer drawn ahead will be ready in time.
  pub(crate) fn follow_stray(&mut self) -> Option<u32> {
    let held_for: u32 = self.stray.follow(self.cascade.get_strayed(&self.drawn_fit))?;
    let is_followed: bool = self.is_swapped()
      || self
        .prefetch
        .is_some_and(|prefetch| BANDS.saturating_sub(prefetch.bands) < held_for);

    (held_for <= RENEW_AHEAD && !is_followed).then_some(held_for)
  }

  /// Returns whether a static layer drawn ahead was swapped in since its map was drawn.
  pub(crate) fn is_swapped(&self) -> bool {
    self.shown_static.is_some_and(|shown| shown != self.static_layer)
  }

  /// Releases its band's view and forgets its draws, so it is drawn afresh when asked for again.
  pub(crate) fn release(&mut self, index: usize) {
    self.band = None;
    self.forget_map(index);
  }

  /// Forgets what its map and layers hold, so all are drawn afresh.
  pub(crate) fn forget_map(&mut self, index: usize) {
    self.drawn = None;
    self.drawn_translucent = None;
    self.forget_static(index);
  }

  /// Forgets this frame's draw, for a frame that was not submitted, with its static layer and dynamic casters.
  pub(crate) fn abandon(&mut self) {
    self.drawn = None;
    self.drawn_translucent = None;
    self.drawn_static = None;
    self.shown_static = None;
    self.drawn_dynamic = None;
    self.received = None;
    self.sway_sweep = None;
  }

  /// Forgets everything it drew after a camera cut, so it is drawn afresh at once.
  pub(crate) fn cut(&mut self) {
    self.abandon();
    self.prefetch = None;
  }

  /// Forgets its static layer and goes back to the cascade's own one, drawn again before it is read.
  pub(crate) fn forget_static(&mut self, index: usize) {
    self.static_layer = index as u32;
    self.drawn_static = None;
    self.shown_static = None;
    self.prefetch = None;
    self.drawn_dynamic = None;
    self.received = None;
    self.sway_sweep = None;
  }
}

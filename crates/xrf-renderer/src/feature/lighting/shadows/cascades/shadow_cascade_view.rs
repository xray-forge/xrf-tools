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

/// One cascade of a level's sun shadow: its fit, the view it is culled and drawn by, and what its map was last drawn
/// at; and, while it keeps a static layer, which layer that is, what it was drawn at, and the next one drawn ahead.
pub(crate) struct ShadowCascadeView {
  pub cascade: SunCascade,
  pub view: ViewBinding,
  /// The view its dynamic casters are drawn by over its whole map, at the fit that holds: the translucent ones every
  /// frame, the opaque ones where its view draws one band of it.
  pub dynamic_view: ViewBinding,
  /// The version and what the scene held when its map was last drawn, or none before it was drawn.
  pub drawn: Option<(u64, usize)>,
  /// The level's clock its map was last drawn at.
  pub drawn_at: LevelTime,
  /// The fit its map was last drawn at, which a fit strayed too far from draws again whatever its stagger.
  pub drawn_fit: SunCascade,
  /// How far its fit has strayed from that, and so how soon it is drawn whatever its stagger.
  pub stray: CascadeStray,
  /// Its turn at the draws it wants.
  pub turn: TimeSliceTurn,
  /// Whether its map holds opaque dynamic casters (movable objects), standing where they stood when drawn:
  /// it draws again once nothing moving lands in it, so none of it stays behind.
  pub has_drawn_moving: bool,
  /// Whether its kept layer holds its static layer and trees as its map was last drawn from, which a frame drawing
  /// only its dynamic casters copies in.
  pub is_kept: bool,
  /// The scene's movable changes and the kinds of opaque dynamic casters its map last drew over its static or kept
  /// layer, none where it drew none: drawn again over its kept layer only once either changed.
  pub drawn_dynamic: Option<(usize, Vec<DrawableKind>)>,
  /// The views its trees were last drawn for, where they were drawn only about the camera's: a swaying cascade, or
  /// one whose trees went into its kept layer.
  pub received: Option<ReceivedViews>,
  /// The level's clock a sweep of its trees' sway started at and the slice it draws next, while one runs.
  pub sway_sweep: Option<(LevelTime, u32)>,
  /// The layer of the static layers its next draw takes, and the contents it was drawn at, none before it was or since
  /// it went stale; and the fit it was drawn at.
  pub static_layer: u32,
  pub drawn_static: Option<usize>,
  pub static_fit: SunCascade,
  /// The static layer its map was last drawn over; none where the map was drawn whole.
  pub shown_static: Option<u32>,
  /// Its next static layer, while one is drawn ahead, and the view its bands are culled and drawn by.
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
      stray: CascadeStray::default(),
      turn: TimeSliceTurn::default(),
      has_drawn_moving: false,
      is_kept: false,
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

  /// Notes its draw this frame as `draw` at `fit`, the scene holding `contents`, at the sway's `time`, with dynamic
  /// casters landing in it or not and kept layers made or not (`has_moving`, `has_kept`).
  pub(crate) fn note_drawn(
    &mut self,
    draw: CascadeDraw,
    fit: SunCascade,
    contents: usize,
    time: LevelTime,
    (has_moving, has_kept): (bool, bool),
  ) {
    self.drawn = Some((fit.version, contents));

    // A kept layer's copy shows the trees as last drawn, so their interval runs on from that draw; a sweep's runs from
    // its start, once its last slice is drawn.
    match draw {
      CascadeDraw::Cached => {}
      CascadeDraw::Banded(_, last) => {
        let started: LevelTime = self.sway_sweep.map_or(time, |(started, _)| started);

        self.sway_sweep = (last < SWEEP_SLICES).then_some((started, last));

        if self.sway_sweep.is_none() {
          self.drawn_at = started;
        }
      }
      _ => {
        self.drawn_at = time;
        self.sway_sweep = None;
      }
    }

    // A kept layer's copy shows the static layer that was drawn over, one swapped in since still to be shown.
    match draw {
      CascadeDraw::Cached => {}
      CascadeDraw::Full => self.shown_static = None,
      _ => self.shown_static = Some(self.static_layer),
    }

    if self.drawn_fit.version != fit.version {
      self.stray = CascadeStray::default();
    }

    self.drawn_fit = fit;
    self.has_drawn_moving = draw != CascadeDraw::Full && has_moving;
    self.is_kept = draw != CascadeDraw::Full && has_kept && has_moving;

    if draw == CascadeDraw::Static {
      self.drawn_static = Some(contents);
      self.static_fit = fit;
      self.prefetch = None;
    }
  }

  /// Follows its fit's stray from the one its map was drawn at, once a frame, and answers how many frames the map still
  /// holds where that is ending: within `RENEW_AHEAD`, and its next static layer, drawn ahead, not there in time.
  pub(crate) fn follow_stray(&mut self) -> Option<u32> {
    let held_for: u32 = self.stray.follow(self.cascade.get_strayed(&self.drawn_fit))?;
    let is_followed: bool = self.is_swapped()
      || self
        .prefetch
        .is_some_and(|prefetch| BANDS.saturating_sub(prefetch.bands) < held_for);

    (held_for <= RENEW_AHEAD && !is_followed).then_some(held_for)
  }

  /// Whether its static layer was replaced by the one drawn ahead since its map was drawn, which still shows the last.
  pub(crate) fn is_swapped(&self) -> bool {
    self.shown_static.is_some_and(|shown| shown != self.static_layer)
  }

  /// Lets go of what it holds, its band's view, and of what its map was drawn at: drawn afresh once it is asked for
  /// again.
  pub(crate) fn release(&mut self, index: usize) {
    self.band = None;
    self.drawn = None;
    self.forget_static(index);
  }

  /// Forgets that its draw this frame was drawn, where the frame was not submitted: drawn again, its static layer, kept
  /// layer and dynamic casters with it.
  pub(crate) fn abandon(&mut self) {
    self.drawn = None;
    self.drawn_static = None;
    self.shown_static = None;
    self.is_kept = false;
    self.drawn_dynamic = None;
    self.received = None;
    self.sway_sweep = None;
  }

  /// Forgets everything it drew, its camera having cut away: its map, its layers and the layer drawn ahead are drawn
  /// afresh, at once as a cascade never drawn is, so none shows what was about the camera before.
  pub(crate) fn cut(&mut self) {
    self.abandon();
    self.prefetch = None;
  }

  /// Forgets its static layer: drawn again before it is read, from the cascade's own layer.
  pub(crate) fn forget_static(&mut self, index: usize) {
    self.static_layer = index as u32;
    self.drawn_static = None;
    self.shown_static = None;
    self.prefetch = None;
    self.is_kept = false;
    self.drawn_dynamic = None;
    self.received = None;
    self.sway_sweep = None;
  }
}

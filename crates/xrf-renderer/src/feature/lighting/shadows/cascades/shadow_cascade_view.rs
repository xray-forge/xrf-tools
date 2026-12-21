use xrf_math::glam::Vec3;

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::level_shadows::SWEEP_SLICES;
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
  /// The view its dynamic casters are drawn by over its whole map, where its view draws one band of it.
  pub dynamic_view: ViewBinding,
  /// The version and what the scene held when its map was last drawn, or none before it was drawn.
  pub drawn: Option<(u64, usize)>,
  /// The level's clock its map was last drawn at.
  pub drawn_at: LevelTime,
  /// The fit its map was last drawn at, which a fit strayed too far from draws again whatever its stagger.
  pub drawn_fit: SunCascade,
  /// Its turn at the draws it wants.
  pub turn: TimeSliceTurn,
  /// Whether its map holds dynamic casters (the grass's cards, movable objects), standing where they stood when drawn:
  /// it draws again once nothing moving lands in it, so none of it stays behind.
  pub has_drawn_moving: bool,
  /// Whether its kept layer holds its static layer and trees as its map was last drawn from, which a frame drawing
  /// only its dynamic casters copies in.
  pub is_kept: bool,
  /// The scene's movable changes and the kinds of dynamic casters its map last drew over its static or kept layer, none
  /// where it drew none: drawn again over its kept layer only once either changed.
  pub drawn_dynamic: Option<(usize, Vec<DrawableKind>)>,
  /// The eye and look its trees were last drawn for, where they were drawn only about the camera's view: a swaying
  /// cascade, or one whose trees went into its kept layer.
  pub received_at: Option<(Vec3, Vec3)>,
  /// The level's clock a sweep of its trees' sway started at and the slice it draws next, while one runs.
  pub sway_sweep: Option<(LevelTime, u32)>,
  /// The layer of the static layers it shows, and the contents its static layer was drawn at, none before it was or
  /// since it went stale; and the fit it was drawn at.
  pub static_layer: u32,
  pub drawn_static: Option<usize>,
  pub static_fit: SunCascade,
  /// The static layer its map was last drawn over, which holds what stands still in it at the map's own fit: the one
  /// before `static_layer` while one swapped in is still to be shown, none where the map was drawn whole or the next
  /// layer is drawn over it.
  pub shown_static: Option<u32>,
  /// Its next static layer, while one is drawn ahead, and the view its bands are culled and drawn by.
  pub prefetch: Option<ShadowPrefetch>,
  pub band: Option<ViewBinding>,
  /// Whether its static layer was just replaced by the one drawn ahead, which its map has yet to show.
  pub is_swapped: bool,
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
      turn: TimeSliceTurn::default(),
      has_drawn_moving: false,
      is_kept: false,
      drawn_dynamic: None,
      received_at: None,
      sway_sweep: None,
      static_layer: index as u32,
      drawn_static: None,
      static_fit: SunCascade::default(),
      shown_static: None,
      prefetch: None,
      band: None,
      is_swapped: false,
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

    // A kept layer's copy shows the trees as last drawn, so their interval runs on from that draw, and a static layer
    // swapped in is still to be shown; a sweep's interval runs from its start, once its last slice is drawn.
    match draw {
      CascadeDraw::Cached => {}
      CascadeDraw::Banded(_, last) => {
        let started: LevelTime = self.sway_sweep.map_or(time, |(started, _)| started);

        self.sway_sweep = (last < SWEEP_SLICES).then_some((started, last));
        self.is_swapped = false;

        if self.sway_sweep.is_none() {
          self.drawn_at = started;
        }
      }
      _ => {
        self.drawn_at = time;
        self.sway_sweep = None;
        self.is_swapped = false;
      }
    }

    match draw {
      CascadeDraw::Cached => {}
      CascadeDraw::Full => self.shown_static = None,
      _ => self.shown_static = Some(self.static_layer),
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

  /// Notes that a band of its next static layer is drawn into `layer`, which its map shows no more.
  pub(crate) fn note_drawn_ahead(&mut self, layer: u32) {
    self.shown_static = self.shown_static.filter(|shown| *shown != layer);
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
    self.received_at = None;
    self.sway_sweep = None;
  }

  /// Forgets everything it drew, its camera having cut away: its map, its layers and the layer drawn ahead are drawn
  /// afresh, at once as a cascade never drawn is, so none shows what was about the camera before.
  pub(crate) fn cut(&mut self) {
    self.abandon();
    self.prefetch = None;
    self.is_swapped = false;
  }

  /// Forgets its static layer: drawn again before it is read, from the cascade's own layer.
  pub(crate) fn forget_static(&mut self, index: usize) {
    self.static_layer = index as u32;
    self.drawn_static = None;
    self.shown_static = None;
    self.prefetch = None;
    self.is_swapped = false;
    self.is_kept = false;
    self.drawn_dynamic = None;
    self.received_at = None;
    self.sway_sweep = None;
  }
}

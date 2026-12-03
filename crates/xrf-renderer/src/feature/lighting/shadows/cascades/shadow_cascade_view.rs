use xrf_math::glam::Vec3;

use crate::feature::lighting::shadows::cascades::shadow_prefetch::ShadowPrefetch;
use crate::feature::lighting::shadows::shadow_view::ShadowView;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::scene::level::level_time::LevelTime;

/// One cascade of a level's sun shadow: its fit, the cut it is culled and drawn by, and what its map was last drawn at;
/// and, while it keeps a static layer, which layer that is, what it was drawn at, and the next one drawn ahead.
pub(crate) struct ShadowCascadeView {
  pub cascade: SunCascade,
  pub cut: ShadowView,
  /// The version and what the scene held when its map was last drawn, or none before it was drawn.
  pub drawn: Option<(u64, usize)>,
  /// The level's clock its map was last drawn at.
  pub drawn_at: LevelTime,
  /// The fit its map was last drawn at, which a fit strayed too far from draws again whatever its stagger.
  pub drawn_fit: SunCascade,
  /// Frames it has waited for a draw it wants.
  pub waited: u32,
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
  /// The level's clock a banded redraw of its trees started at and the band it draws next, while one runs.
  pub sway_sweep: Option<(LevelTime, u32)>,
  /// The layer of the static layers it shows, and the contents its static layer was drawn at, none before it was or
  /// since it went stale; and the fit it was drawn at.
  pub static_layer: u32,
  pub drawn_static: Option<usize>,
  pub static_fit: SunCascade,
  /// Its next static layer, while one is drawn ahead, and the cut its bands are culled and drawn by.
  pub prefetch: Option<ShadowPrefetch>,
  pub band: Option<ShadowView>,
  /// Whether its static layer was just replaced by the one drawn ahead, which its map has yet to show.
  pub is_swapped: bool,
}

impl ShadowCascadeView {
  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout, index: usize) -> Self {
    Self {
      cascade: SunCascade::default(),
      cut: ShadowView::new(device, view_layout, "sun shadow"),
      drawn: None,
      drawn_at: LevelTime::default(),
      drawn_fit: SunCascade::default(),
      waited: 0,
      has_drawn_moving: false,
      is_kept: false,
      drawn_dynamic: None,
      received_at: None,
      sway_sweep: None,
      static_layer: index as u32,
      drawn_static: None,
      static_fit: SunCascade::default(),
      prefetch: None,
      band: None,
      is_swapped: false,
    }
  }

  /// Lets go of what it holds, its cut's lists and its band, and of what its map was drawn at: drawn afresh once it is
  /// asked for again.
  pub(crate) fn release(&mut self, index: usize) {
    self.cut.release_lists();
    self.band = None;
    self.drawn = None;
    self.forget_static(index);
  }

  /// Forgets that its draw this frame was drawn, where the frame was not submitted: drawn again, its static layer, kept
  /// layer and dynamic casters with it.
  pub(crate) fn abandon(&mut self) {
    self.drawn = None;
    self.drawn_static = None;
    self.is_kept = false;
    self.drawn_dynamic = None;
    self.received_at = None;
    self.sway_sweep = None;
  }

  /// Forgets its static layer: drawn again before it is read, from the cascade's own layer.
  pub(crate) fn forget_static(&mut self, index: usize) {
    self.static_layer = index as u32;
    self.drawn_static = None;
    self.prefetch = None;
    self.is_swapped = false;
    self.is_kept = false;
    self.drawn_dynamic = None;
    self.received_at = None;
    self.sway_sweep = None;
  }
}

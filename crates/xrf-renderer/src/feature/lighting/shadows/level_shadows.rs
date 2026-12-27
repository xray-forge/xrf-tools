use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES, RenderAppliedReport, RenderAppliedShadows,
  RenderShadowSettings,
};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::cascades::translucent_cadence::TranslucentCadence;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::lighting::sun::sun_motion::SunMotion;

mod level_shadows_cascade;
mod level_shadows_frame;
mod level_shadows_offers;
mod level_shadows_record;

/// Passes of each cascade in the timings, in the order a job lists them.
///
/// They are a whole draw with its foliage layer; a static layer drawn, copied in, and the trees' trunks and leaves
/// drawn over; the copy with the trees alone; a kept layer's copy; and a band of the next static layer.
static WHOLE_PASSES: [[&str; 2]; RENDER_MAX_SHADOW_CASCADES] = [
  ["sun shadow 0", "sun shadow foliage 0"],
  ["sun shadow 1", "sun shadow foliage 1"],
  ["sun shadow 2", "sun shadow foliage 2"],
  ["sun shadow 3", "sun shadow foliage 3"],
];
static STATIC_PASSES: [[&str; 4]; RENDER_MAX_SHADOW_CASCADES] = [
  [
    "sun shadow static 0",
    "sun shadow copy 0",
    "sun shadow sway 0",
    "sun shadow foliage 0",
  ],
  [
    "sun shadow static 1",
    "sun shadow copy 1",
    "sun shadow sway 1",
    "sun shadow foliage 1",
  ],
  [
    "sun shadow static 2",
    "sun shadow copy 2",
    "sun shadow sway 2",
    "sun shadow foliage 2",
  ],
  [
    "sun shadow static 3",
    "sun shadow copy 3",
    "sun shadow sway 3",
    "sun shadow foliage 3",
  ],
];
static SWAY_PASSES: [[&str; 3]; RENDER_MAX_SHADOW_CASCADES] = [
  ["sun shadow sway 0", "sun shadow copy 0", "sun shadow foliage 0"],
  ["sun shadow sway 1", "sun shadow copy 1", "sun shadow foliage 1"],
  ["sun shadow sway 2", "sun shadow copy 2", "sun shadow foliage 2"],
  ["sun shadow sway 3", "sun shadow copy 3", "sun shadow foliage 3"],
];
static KEPT_PASSES: [[&str; 1]; RENDER_MAX_SHADOW_CASCADES] = [
  ["sun shadow kept 0"],
  ["sun shadow kept 1"],
  ["sun shadow kept 2"],
  ["sun shadow kept 3"],
];
static BAND_PASSES: [[&str; 1]; RENDER_MAX_SHADOW_CASCADES] = [
  ["sun shadow band 0"],
  ["sun shadow band 1"],
  ["sun shadow band 2"],
  ["sun shadow band 3"],
];

/// Milliseconds of each cascade's whole draw and of its trees over its static layer, before the timer has measured one.
const WHOLE_SEEDS: [f32; RENDER_MAX_SHADOW_CASCADES] = [0.35, 0.45, 0.7, 1.0];
const SWAY_SEEDS: [f32; RENDER_MAX_SHADOW_CASCADES] = [0.12, 0.15, 0.25, 0.35];
/// Milliseconds of a kept layer's copy, before the timer has measured one.
const KEPT_SEED: f32 = 0.12;

/// Margin the sun's pass keeps a point off a map's edge, as a share of the map (`EDGE` in `common/sun_shadow.wgsl`).
const SUN_SHADOW_EDGE: f32 = 0.02;
/// Sampling of a kind's reach for the cascades it lands in: the rays along a side of the screen's grid, and the shares
/// of the reach sampled on each ray, close ones included for the nearest cascade.
const SEEN_GRID: u32 = 5;
const SEEN_SHARES: [f32; 7] = [0.05, 0.1, 0.2, 0.35, 0.5, 0.75, 1.0];

/// Smallest blend band of the nearest cascades, as a share of their map, and how many cascades it applies to.
///
/// Their texels are fine enough that a tuft's self-shadow differs from the next cascade's, and a narrow band shows as a
/// pop where the cascade's edge sweeps across the grass.
const NEAR_BLEND: f32 = 0.2;
const NEAR_BLENDED: usize = 2;

/// First cascade that keeps a second static layer to draw its next one ahead: the far ones, whose static draws cost
/// most.
pub(super) const BANDED_FROM: usize = 2;
/// Bands a static layer drawn ahead is split into, at most one a frame, and the most frames a band waits.
pub(crate) const BANDS: u32 = 4;
const BAND_WAIT_MOST: u32 = 2;
/// Slices of rows a sweep of the trees' sway is paced by.
///
/// Each turn draws the slices its interval has reached since the sweep started, which spreads the redraw evenly over
/// frames.
pub(crate) const SWEEP_SLICES: u32 = 16;
/// Most slices a sweep draws for each frame its turns are apart: half of it.
///
/// The nearest cascade draws every frame, so it slows its sweep below twice its rate instead of drawing it whole each
/// frame. A farther one may draw its whole sweep at once, which happens below 60 frames a second at the default rates.
pub(crate) const SWEEP_MOST: u32 = SWEEP_SLICES / 2;
/// Turns of each cascade's sweep, as a period in frames and an offset.
///
/// They are spread so a frame draws two cascades' runs, larger ones, rather than four, and pays each draw's cull and
/// restore half as often.
pub(crate) const SWEEP_TURNS: [(u64, u64); RENDER_MAX_SHADOW_CASCADES] = [(1, 0), (2, 1), (4, 0), (4, 2)];
/// Share of a static layer's margin past which its next is drawn ahead.
const PREFETCH_HOLD: f32 = 0.5;
/// Frames before a cascade's map stops holding that its static layer is asked for anew.
///
/// With the frame it stops on, that is one for each cascade but the nearest, which is always drawn at once.
pub(crate) const RENEW_AHEAD: u32 = RENDER_MAX_SHADOW_CASCADES as u32 - 2;
/// Count of static layers: one for each cascade, and a second for each drawn ahead.
const STATIC_LAYERS: u32 = (2 * RENDER_MAX_SHADOW_CASCADES - BANDED_FROM) as u32;

/// A cascade's draw offered this frame: its index, draw, fit and scene contents, and the ticket of its kept layer's
/// copy, drawn in its place while it waits.
struct CascadeOffer {
  index: usize,
  draw: CascadeDraw,
  fit: SunCascade,
  contents: usize,
  cached: Option<TimeSliceTicket>,
}

/// A cascade drawn this frame: its index, its draw, and its cut's slot of the shadow culls when it is culled.
#[derive(Clone, Copy)]
struct CascadeDue {
  index: usize,
  draw: CascadeDraw,
  slot: Option<u32>,
}

/// A band of a far cascade's next static layer drawn this frame: its cascade, its index in `BANDS`, its static layer,
/// and its cut's slot of the shadow culls.
#[derive(Clone, Copy)]
struct BandDue {
  index: usize,
  band: u32,
  layer: u32,
  slot: u32,
}

/// The draw a cascade asks for: its kind and fit, whether it must be drawn at once, the frames its map still holds when
/// that is ending, and whether its kept layer's copy is drawn while it waits.
struct CascadeRequest {
  draw: CascadeDraw,
  fit: SunCascade,
  is_urgent: bool,
  held_for: Option<u32>,
  is_cached_while_waiting: bool,
}

/// State of the dynamic casters for a cascade keeping a static layer: whether any land in it, and whether its map still
/// shows them where they stand.
struct CascadeSplit {
  has_moving: bool,
  is_dynamic_current: bool,
}

/// Dynamic casters of a drawable kind this frame, and the cascades they land in.
struct LandedCasters {
  casters: DynamicCasters,
  cascades: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl LandedCasters {
  /// Returns whether they land in a cascade and are drawn into its map.
  fn is_opaque_in(&self, index: usize) -> bool {
    self.cascades[index] && self.casters.opacity.is_opaque()
  }

  /// Returns whether they land in a cascade and are drawn into its translucent layer.
  fn is_translucent_in(&self, index: usize) -> bool {
    self.cascades[index] && !self.casters.opacity.is_opaque()
  }
}

/// Point of a kind's reach the camera sees, the cascade that shades it so far, and whether it blends into the next
/// there.
struct SeenPoint {
  point: Vec3,
  shaded_by: Option<usize>,
  is_blended: bool,
}

/// Sun shadow of a level: cascades fitted along the camera's view every frame, and drawn only when needed.
///
/// A cascade is drawn when its box moved, the scene changed under it, its trees' sway shows, or its dynamic casters
/// changed. The casters are split by how often they move:
///
/// - still casters go into the static layer;
/// - trees are drawn over its copy at the sway's interval, and their leaves into the foliage layer;
/// - opaque dynamic casters (movable objects) are drawn over a kept layer when they change;
/// - translucent dynamic casters (the grass's cards) go into a layer of their own, skipping the frames that
///   still leave it drawn 60 times a second.
#[derive(Default)]
pub(crate) struct LevelShadows {
  /// Maps, held while any cascade is drawn.
  maps: Option<SunShadowMaps>,
  /// Static layers, held while any cascade is drawn and the trees sway or dynamic casters cast.
  statics: Option<SunShadowMaps>,
  /// Kept layers of the cascades opaque dynamic casters reach, held while they cast.
  ///
  /// Each holds its static layer with the trees as last drawn, so the casters can be redrawn between the trees'
  /// redraws.
  kept: Option<SunShadowMaps>,
  values: ShadowUniform,
  /// Turn of the sun, which each cascade's map is drawn ahead of.
  sun: SunMotion,
  /// Frames each cascade's translucent layer is drawn on.
  cadence: TranslucentCadence,
  cascades: Vec<ShadowCascadeView>,
  /// Cascade draws offered this frame, and the cascades whose bands are.
  offers: Vec<CascadeOffer>,
  band_offers: Vec<usize>,
  /// Cascades and bands this frame draws, as `commit_cascades` took them.
  due: Vec<CascadeDue>,
  bands: Vec<BandDue>,
  /// Cascades whose translucent layer this frame draws.
  translucents: Vec<usize>,
  /// Dynamic casters of this frame by kind, and the cascades they land in.
  ///
  /// A kind culled by reach lands in each cascade that shades a visible point of its reach, so its shadows end where it
  /// does and not at a cascade's edge. One culled by bounds lands in each cascade whose map can show any of it.
  dynamic: Vec<LandedCasters>,
}

impl LevelShadows {
  /// Takes over the maps of `last`; its cascades are not taken, so every one is drawn afresh.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.maps = last.maps;
    self.statics = last.statics;
    self.kept = last.kept;
  }

  /// Returns whether any opaque dynamic casters land in a cascade this frame.
  fn has_moving(&self, index: usize) -> bool {
    self.dynamic.iter().any(|landed| landed.is_opaque_in(index))
  }

  /// Lists the opaque dynamic casters landing in a cascade this frame, in the order they were offered.
  fn list_landed(&self, index: usize) -> impl Iterator<Item = DynamicCasters> + Clone + '_ {
    self
      .dynamic
      .iter()
      .filter(move |landed| landed.is_opaque_in(index))
      .map(|landed| landed.casters)
  }

  /// Returns the view of each cascade that draws `kind`'s opaque dynamic casters this frame, over a static or kept
  /// layer.
  pub(crate) fn get_drawn_cascades(&self, kind: DrawableKind) -> [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] {
    let mut drawn: [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

    for CascadeDue { index, draw, .. } in &self.due {
      if *draw != CascadeDraw::Full && self.list_landed(*index).any(|casters| casters.kind == kind) {
        drawn[*index] = Some(self.cascades[*index].drawn_fit.view);
      }
    }

    drawn
  }

  /// Returns the `kept` layer the trees of `draw` go into, when dynamic casters land in the cascade (`has_moving`).
  ///
  /// Returns `None` when they go straight into its map, or the draw puts no trees over a layer.
  pub(crate) fn get_kept_target<T: Copy>(draw: CascadeDraw, kept: Option<T>, has_moving: bool) -> Option<T> {
    match draw {
      CascadeDraw::Static | CascadeDraw::Swaying | CascadeDraw::Banded(..) => kept.filter(|_| has_moving),
      CascadeDraw::Full | CascadeDraw::Cached => None,
    }
  }

  /// Returns whether any of a kind's casters' `bounds` reaches one of the `fits` a cascade may draw at, by the same
  /// test as its cull.
  pub(crate) fn is_cast_into(fits: &[CameraFrustum], bounds: impl IntoIterator<Item = Vec4>) -> bool {
    bounds
      .into_iter()
      .any(|sphere| fits.iter().any(|frustum| frustum.reaches(sphere)))
  }

  /// Returns whether a cascade's map still shows the opaque dynamic casters landing in it (`landed`) where they stand.
  ///
  /// Its last draw of them (`drawn`: the movable changes then, and the kinds) must have the same kinds, and
  /// `is_changed_since` must find no change since.
  pub(crate) fn is_dynamic_current(
    drawn: Option<&(usize, Vec<DrawableKind>)>,
    landed: impl Iterator<Item = DynamicCasters>,
    is_changed_since: impl Fn(usize) -> bool,
  ) -> bool {
    drawn.is_some_and(|(contents, kinds)| {
      landed.map(|casters| casters.kind).eq(kinds.iter().copied()) && !is_changed_since(*contents)
    })
  }

  /// Returns how many of the nearest cascades casters within `reach` metres of the eye are drawn into: up to the first
  /// whose width covers the reach.
  pub(crate) fn get_reached_count(settings: &RenderShadowSettings, reach: f32) -> usize {
    let count: usize = settings.get_cascade_count();

    (0..count)
      .position(|index| settings.get_cascade_width(index) >= reach)
      .map_or(count, |index| index + 1)
  }

  /// Returns the cascades whose translucent layer this frame draws.
  #[cfg(test)]
  pub(crate) fn get_drawn_translucents(&self) -> &[usize] {
    &self.translucents
  }

  /// Returns the maps, held while any cascade is drawn.
  pub(crate) fn get_maps(&self) -> Option<&SunShadowMaps> {
    self.maps.as_ref()
  }

  /// Writes the cascades `settings` ask for and the maps' resolution into `applied`, or none without a cascade.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, settings: &RenderShadowSettings) {
    let cascades: usize = settings.get_cascade_count();

    applied.shadows = (cascades > 0).then(|| RenderAppliedShadows {
      cascades: settings.cascades[..cascades].to_vec(),
      resolution: self.maps.as_ref().map_or(0, |maps| maps.resolution),
      filter: settings.filter,
    });
  }

  /// Returns the uniform that passes lit by the sun sample this frame's cascades by.
  pub(crate) fn get_values(&self) -> &ShadowUniform {
    &self.values
  }

  /// Creates the maps at `resolution` before the frame draws, again when it changed, or releases them when it is
  /// `None`.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, resolution: Option<u32>) {
    let Some(resolution) = resolution else {
      self.release();

      return;
    };
    let resolution: u32 = resolution.clamp(1, device.limits().max_texture_dimension_2d);

    if self.maps.as_ref().is_none_or(|maps| maps.resolution != resolution) {
      self.make_maps(device, resolution, 0);
    }
  }

  /// Creates the maps, with a translucent layer for the nearest `translucents` cascades; every cascade is drawn again.
  fn make_maps(&mut self, device: &wgpu::Device, resolution: u32, translucents: u32) {
    self.maps = Some(SunShadowMaps::new(device, resolution, translucents));
    self.statics = None;
    self.kept = None;

    for (index, cascade) in self.cascades.iter_mut().enumerate() {
      cascade.forget_map(index);
    }
  }

  /// Releases everything it holds.
  fn release(&mut self) {
    self.maps = None;
    self.statics = None;
    self.kept = None;

    for (index, cascade) in self.cascades.iter_mut().enumerate() {
      cascade.release(index);
    }
  }
}

impl ViewFeature for LevelShadows {
  /// Forgets the draws of this frame's cascades and translucent layers, and restarts the static layers drawn ahead.
  fn abandon_frame(&mut self) {
    for due in std::mem::take(&mut self.due) {
      self.cascades[due.index].abandon();
    }

    for band in std::mem::take(&mut self.bands) {
      self.cascades[band.index].prefetch = None;
    }

    for index in std::mem::take(&mut self.translucents) {
      self.cascades[index].drawn_translucent = None;
    }
  }

  /// Draws every cascade afresh at once after a camera cut, since their trees and the layers drawn ahead followed the
  /// old camera.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Cut {
      for cascade in &mut self.cascades {
        cascade.cut();
      }
    }
  }
}

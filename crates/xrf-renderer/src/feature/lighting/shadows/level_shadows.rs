use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, CameraView, RENDER_MAX_SHADOW_CASCADES, RenderAppliedReport, RenderAppliedShadows,
  RenderShadowSettings,
};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::drawable::casters::dynamic_casters::DynamicCasters;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::lighting::sun::sun_cascade::SunCascade;

mod level_shadows_cascade;
mod level_shadows_frame;
mod level_shadows_offers;
mod level_shadows_record;

/// Each cascade's passes, as the frame's timings name them, in the order a job lists them: a whole draw and its foliage
/// layer's; its static layer drawn, copied in, the trees' trunks drawn over it and their leaves into the foliage layer;
/// the copy with the trees alone; its kept layer's copy; and a band of its next static layer drawn ahead.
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

/// Milliseconds each cascade's whole draw costs before the timer measured one, the farther covering more; and its
/// trees over its static layer's copy.
const WHOLE_SEEDS: [f32; RENDER_MAX_SHADOW_CASCADES] = [0.35, 0.45, 0.7, 1.0];
const SWAY_SEEDS: [f32; RENDER_MAX_SHADOW_CASCADES] = [0.12, 0.15, 0.25, 0.35];
/// Milliseconds a kept layer's copy costs before the timer measured one.
const KEPT_SEED: f32 = 0.12;
/// Metres the camera moves and degrees it turns at most before trees kept only where it saw their shadows are drawn
/// again, within the widening of the frustum they were kept for.
const RECEIVED_MOVE_MOST: f32 = 4.0;
const RECEIVED_TURN_MOST: f32 = 10.0;

/// The share of a map's edge the sun's pass keeps a point off (`EDGE` in `common/sun_shadow.wgsl`).
const SUN_SHADOW_EDGE: f32 = 0.02;
/// Where the reach of what moves every frame is sampled for the cascades it lands in: rays a side of the screen's grid,
/// and the shares of the reach each ray is sampled at, close ones too, where the nearest cascade shades.
const SEEN_GRID: u32 = 5;
const SEEN_SHARES: [f32; 7] = [0.05, 0.1, 0.2, 0.35, 0.5, 0.75, 1.0];

/// The share of its map the nearest cascades blend into the next over at least, and how many of them do: their texels
/// are fine enough that a tuft's self-shadow differs from the next cascade's, which a band as narrow as the far ones'
/// shows as a pop where the cascade's edge sweeps across the grass with the camera.
const NEAR_BLEND: f32 = 0.2;
const NEAR_BLENDED: usize = 2;

/// The first cascade that keeps a second static layer, which its next is drawn into ahead of the turn that would stale
/// the one shown: the far ones, whose static draws cost the most.
pub(super) const BANDED_FROM: usize = 2;
/// Bands a static layer drawn ahead is drawn in, one a frame at most, and the most frames a band waits.
pub(crate) const BANDS: u32 = 4;
const BAND_WAIT_MOST: u32 = 2;
/// Slices of rows a sweep of the trees' sway is paced by: each of its turns draws the run of them its interval has
/// reached since the sweep started, so a cascade spends a steady share of its turns rather than redraw its trees whole.
pub(crate) const SWEEP_SLICES: u32 = 16;
/// The most slices a sweep draws for each frame its turns are apart: half of one, so the nearest cascade, drawing every
/// frame, slows its sweep below twice its rate rather than draw it whole each frame. A farther one's turns allow its
/// whole sweep at once, which it draws only where they fall an interval or more apart: below 60 frames a second at
/// the default rates.
pub(crate) const SWEEP_MOST: u32 = SWEEP_SLICES / 2;
/// The frames each cascade's sweep draws on, as every so many frames and from which: the nearest every frame, the
/// next every other one and the far two every fourth, apart, so a frame draws two cascades' runs, each the larger,
/// rather than four, each draw's cull and restore paid half as often.
pub(crate) const SWEEP_TURNS: [(u64, u64); RENDER_MAX_SHADOW_CASCADES] = [(1, 0), (2, 1), (4, 0), (4, 2)];
/// The share of what a static layer may hold past which its next is drawn ahead.
const PREFETCH_HOLD: f32 = 0.5;
/// Frames before its map stops holding a cascade's static layer is asked for anew: with the frame it stops on, one for
/// each cascade but the nearest, which draws every frame it moves.
pub(crate) const RENEW_AHEAD: u32 = RENDER_MAX_SHADOW_CASCADES as u32 - 2;
/// Static layers kept: one a cascade, and a second for each drawn ahead.
const STATIC_LAYERS: u32 = (2 * RENDER_MAX_SHADOW_CASCADES - BANDED_FROM) as u32;

/// A cascade's draw offered this frame on its turn: which, how it would be drawn, the fit it is drawn at, and what the
/// scene holds; and the ticket of its kept layer's copy with its dynamic casters, drawn in its place where it waits.
struct CascadeOffer {
  index: usize,
  draw: CascadeDraw,
  fit: SunCascade,
  contents: usize,
  cached: Option<TimeSliceTicket>,
}

/// A cascade drawn this frame: which, how, and its cut's slot of the view's shadow culls where it is culled.
#[derive(Clone, Copy)]
struct CascadeDue {
  index: usize,
  draw: CascadeDraw,
  slot: Option<u32>,
}

/// A band of a far cascade's next static layer drawn this frame: of which cascade, which of its `BANDS`, the static
/// layer it goes into, and its cut's slot of the view's shadow culls.
#[derive(Clone, Copy)]
struct BandDue {
  index: usize,
  band: u32,
  layer: u32,
  slot: u32,
}

/// The draw a cascade asks for: how it is drawn, the fit it is drawn at, whether it is drawn at once whatever its
/// stagger, the frames its map still holds where that is ending, and whether its kept layer's copy with its dynamic
/// casters is drawn in its place while it waits.
struct CascadeRequest {
  draw: CascadeDraw,
  fit: SunCascade,
  is_urgent: bool,
  held_for: Option<u32>,
  is_cached_while_waiting: bool,
}

/// What a cascade keeping a static layer is offered by: whether dynamic casters land in it, and whether its map still
/// shows them as they stand.
struct CascadeSplit {
  has_moving: bool,
  is_dynamic_current: bool,
}

/// A drawable kind's dynamic casters, as this frame offered them, and the cascades they land in.
struct LandedCasters {
  casters: DynamicCasters,
  cascades: [bool; RENDER_MAX_SHADOW_CASCADES],
}

impl LandedCasters {
  /// Whether they land in a cascade and are drawn into its map.
  fn is_opaque_in(&self, index: usize) -> bool {
    self.cascades[index] && self.casters.opacity.is_opaque()
  }

  /// Whether they land in a cascade and are drawn into its translucent layer.
  fn is_translucent_in(&self, index: usize) -> bool {
    self.cascades[index] && !self.casters.opacity.is_opaque()
  }
}

/// A point of a kind's reach the camera sees: the cascade it is shaded by so far, as the sun's pass chooses one, and
/// whether it blends into the next there.
struct SeenPoint {
  point: Vec3,
  shaded_by: Option<usize>,
  is_blended: bool,
}

/// A level's sun shadow: its cascades fitted along the camera's view every frame, each culled and drawn into its map
/// only when its box moved, the scene changed under it, its trees' sway shows or what moves in it changed.
/// Its casters go by how often they move: what stands still into a cascade's static layer, the trees swaying over its
/// copy at the sway's interval, their leaves into its foliage layer beside the map, the drawable kinds' opaque dynamic
/// casters (movable objects) over a kept layer whenever they change, and their translucent ones (the grass's cards)
/// into a layer beside the map every frame.
#[derive(Default)]
pub(crate) struct LevelShadows {
  /// The maps, while any cascade is drawn.
  maps: Option<SunShadowMaps>,
  /// The cascades' static layers, while any cascade is drawn and the trees sway or any dynamic casters cast.
  statics: Option<SunShadowMaps>,
  /// The kept layers of the cascades opaque dynamic casters reach, while they cast: each its static layer with the
  /// trees over it as last drawn, which they are drawn over whenever they change while the trees redraw at their
  /// interval.
  kept: Option<SunShadowMaps>,
  values: ShadowUniform,
  cascades: Vec<ShadowCascadeView>,
  /// The cascades' draws offered this frame, and their bands drawn ahead, by cascade.
  offers: Vec<CascadeOffer>,
  band_offers: Vec<usize>,
  /// The cascades and the bands this frame draws, as `commit_cascades` took them.
  due: Vec<CascadeDue>,
  bands: Vec<BandDue>,
  /// The cascades whose translucent layer this frame draws.
  translucents: Vec<usize>,
  /// The dynamic casters this frame, by kind, and the cascades they land in: by reach, each the sun's pass samples
  /// somewhere in their reach the camera sees, so their shadows end where they end (the grass's where the cards fade
  /// out) and not at the edge of a cascade the view turns; by bounds, each whose map can show any of them.
  dynamic: Vec<LandedCasters>,
}

impl LevelShadows {
  /// Whether any opaque dynamic casters land in a cascade this frame.
  fn has_moving(&self, index: usize) -> bool {
    self.dynamic.iter().any(|landed| landed.is_opaque_in(index))
  }

  /// The kinds whose opaque dynamic casters land in a cascade this frame, in the order the frame offered them.
  fn list_landed(&self, index: usize) -> impl Iterator<Item = DynamicCasters> + Clone + '_ {
    self
      .dynamic
      .iter()
      .filter(move |landed| landed.is_opaque_in(index))
      .map(|landed| landed.casters)
  }

  /// The view each cascade this frame draws `kind`'s opaque dynamic casters into is drawn at: those drawn over a static
  /// or kept layer that it lands in.
  pub(crate) fn get_drawn_cascades(&self, kind: DrawableKind) -> [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] {
    let mut drawn: [Option<CameraView>; RENDER_MAX_SHADOW_CASCADES] = [None; RENDER_MAX_SHADOW_CASCADES];

    for CascadeDue { index, draw, .. } in &self.due {
      if *draw != CascadeDraw::Full && self.list_landed(*index).any(|casters| casters.kind == kind) {
        drawn[*index] = Some(self.cascades[*index].drawn_fit.view);
      }
    }

    drawn
  }

  /// The `kept` layer a cascade's trees drawn as `draw` go into, copied into its map under its dynamic casters: where
  /// any land in it (`has_moving`). None where they go into its map, or it draws no trees over a layer.
  pub(crate) fn get_kept_target<T: Copy>(draw: CascadeDraw, kept: Option<T>, has_moving: bool) -> Option<T> {
    match draw {
      CascadeDraw::Static | CascadeDraw::Swaying | CascadeDraw::Banded(..) => kept.filter(|_| has_moving),
      CascadeDraw::Full | CascadeDraw::Cached => None,
    }
  }

  /// Whether any of a kind's casters' `bounds` reaches a fit a cascade may draw at (`fits`), as the cull it is drawn by
  /// keeps a caster: whatever it can draw into the map lands in the cascade.
  pub(crate) fn is_cast_into(fits: &[CameraFrustum], bounds: impl IntoIterator<Item = Vec4>) -> bool {
    bounds
      .into_iter()
      .any(|sphere| fits.iter().any(|frustum| frustum.reaches(sphere)))
  }

  /// Whether a cascade's map still shows the opaque dynamic casters landing in it (`landed`) as they stand: its last
  /// draw of them (`drawn`, the scene's movable changes then and the kinds drawn) took the same kinds, and
  /// `is_changed_since` finds no change since where the cascade reaches.
  pub(crate) fn is_dynamic_current(
    drawn: Option<&(usize, Vec<DrawableKind>)>,
    landed: impl Iterator<Item = DynamicCasters>,
    is_changed_since: impl Fn(usize) -> bool,
  ) -> bool {
    drawn.is_some_and(|(contents, kinds)| {
      landed.map(|casters| casters.kind).eq(kinds.iter().copied()) && !is_changed_since(*contents)
    })
  }

  /// How many of the nearest cascades casters standing `reach` metres from the eye are drawn into: the nearest whose
  /// width covers the reach and every nearer one.
  pub(crate) fn get_reached_count(settings: &RenderShadowSettings, reach: f32) -> usize {
    let count: usize = settings.get_cascade_count();

    (0..count)
      .position(|index| settings.get_cascade_width(index) >= reach)
      .map_or(count, |index| index + 1)
  }

  /// The maps, while any cascade is drawn.
  pub(crate) fn get_maps(&self) -> Option<&SunShadowMaps> {
    self.maps.as_ref()
  }

  /// Writes into `applied` the cascades `settings` ask for this frame and the maps' resolution, none without a cascade.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, settings: &RenderShadowSettings) {
    let cascades: usize = settings.get_cascade_count();

    applied.shadows = (cascades > 0).then(|| RenderAppliedShadows {
      cascades: settings.cascades[..cascades].to_vec(),
      resolution: self.maps.as_ref().map_or(0, |maps| maps.resolution),
      filter: settings.filter,
    });
  }

  /// What the passes lit by the sun sample its cascades by, as this frame fitted them.
  pub(crate) fn get_values(&self) -> &ShadowUniform {
    &self.values
  }

  /// Makes the maps at the `resolution` the settings ask for while any cascade is drawn, again where it changed, so the
  /// sun binds them before the frame draws; lets them go while none is (no `resolution`).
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

  /// Makes the maps anew, the nearest `translucents` cascades with a translucent layer: every cascade draws again.
  fn make_maps(&mut self, device: &wgpu::Device, resolution: u32, translucents: u32) {
    self.maps = Some(SunShadowMaps::new(device, resolution, translucents));
    self.statics = None;
    self.kept = None;

    for (index, cascade) in self.cascades.iter_mut().enumerate() {
      cascade.drawn = None;
      cascade.forget_static(index);
    }
  }

  /// Lets go of everything it holds, made again once it is asked for.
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
  /// Forgets that the cascades the frame drew were drawn: each draws again, and a static layer drawn ahead starts again.
  fn abandon_frame(&mut self) {
    for due in std::mem::take(&mut self.due) {
      self.cascades[due.index].abandon();
    }

    for band in std::mem::take(&mut self.bands) {
      self.cascades[band.index].prefetch = None;
    }
  }

  /// Draws every cascade afresh at once after a cut, since what each holds was drawn about the camera before it: the
  /// trees only where that camera saw their shadows, the layers ahead for where it was heading.
  fn restart(&mut self, restart: ViewRestart) {
    if restart == ViewRestart::Cut {
      for cascade in &mut self.cascades {
        cascade.cut();
      }
    }
  }
}

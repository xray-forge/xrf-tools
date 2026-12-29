use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderPoolUse, StaticLayout};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;
use xrf_visual::LightDescription;

use crate::feature::lighting::shadows::atlas::light_face_rank::LightFaceRank;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::lighting::shadows::atlas::light_shadow_entry::LightShadowEntry;
use crate::feature::lighting::shadows::atlas::light_shadow_maps::LightShadowMaps;
use crate::feature::lighting::shadows::atlas::light_shadow_needs::LightShadowNeeds;
use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;
use crate::feature::lighting::shadows::atlas::shadow_tile::ShadowTile;
use crate::feature::lighting::shadows::atlas::shadow_tile_allocator::ShadowTileAllocator;
use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::feature::scene::drawable::casters::light_casters::LightCasters;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::feature::scene::statics::cull::shadow_cull_uniform::SHADOW_CULL_VIEWS;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::lighting::lamp::light_shadow_size::LIGHT_SHADOW_MIN_SIZE;
use crate::pass::view::view_binding::ViewBinding;

mod level_light_shadows_asks;
mod level_light_shadows_faces;
mod level_light_shadows_record;
mod level_light_shadows_settle;

/// Most shadow faces offered in one frame, each a view of the recording view's shadow culls.
///
/// Pressing faces go past it, as many as the culls have slots (`ShadowCulls::MOST_SLOTS`).
const FACE_BUDGET: usize = SHADOW_CULL_VIEWS;

/// Timer names of the passes that draw a frame's faces. The view's shadow cull culls them with its other views.
static FACE_PASSES: [&str; 3] = ["light shadows", "light shadow static", "light shadow translucent"];

/// Set of a light's faces: the one it lights with, or the one drawn at another size to replace it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum FaceSet {
  Shown,
  Next,
}

/// Key of a face: its light, its set, and its index in the set.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct FaceKey {
  handle: ProxyHandle<LightDescription>,
  set: FaceSet,
  face: usize,
}

/// Draw order of the faces.
///
/// Faces in view come first, then stale ones before those only moved or swaying (`is_current`), then by `by`: stale
/// faces nearest first, the others drawn longest ago first.
#[derive(Clone, Copy, Debug)]
struct FaceOrder {
  is_away: bool,
  is_current: bool,
  by: LightFaceRank,
}

/// A face wanting a draw, with its order and the frames it may wait; zero draws it at once.
#[derive(Clone, Copy, Debug)]
struct FaceCandidate {
  order: FaceOrder,
  key: FaceKey,
  wait_most: u32,
  /// Whether it is offered past `FACE_BUDGET`.
  ///
  /// It is when its camera cut away and it is stale, when it holds nothing and leaves a light in view unlit, or when
  /// the last frame's shadow culls had no slot left for it.
  is_pressing: bool,
}

/// A face this frame draws: its camera in `views`, its slot of the shadow culls, its square of the atlas, how it is
/// drawn, and the drawable kinds cast into its translucent tile.
#[derive(Clone, Copy, Debug)]
struct FaceDue {
  view: usize,
  slot: u32,
  tile: ShadowTile,
  draw: FaceDraw,
  casting: DrawableKinds,
}

/// Record of a face drawn this frame: its light and its square.
#[derive(Clone, Copy, Debug)]
struct FaceDrawn {
  handle: ProxyHandle<LightDescription>,
  tile: ShadowTile,
}

/// A face due this frame, with the draws of its range of the culled lists.
#[derive(Clone, Copy)]
struct FaceSlot {
  due: FaceDue,
  layouts: [StaticDrawParameters; StaticLayout::COUNT],
}

/// Way a face due this frame is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FaceDraw {
  /// Clears its tile and draws every caster, while nothing sways in its light.
  Whole,
  /// Draws the still casters into its static tile, restores its tile from it, and draws the trees over.
  Static,
  /// Restores its tile from its static tile and draws the trees over.
  Swaying,
}

/// Cost of one texel of a face in milliseconds, before the timer has measured one.
const FACE_SEED: f32 = 7.6e-7;

/// Most frames a face waits when it is stale, and when only what sways in it changed.
///
/// A stale face holds nothing yet or the scene changed under it. Faces wait none when their light moved, as the shadow
/// would trail it, or when they leave a light in view unlit.
const STALE_WAIT_MOST: u32 = 2;
const SWAY_WAIT_MOST: u32 = 8;

/// Range of a light's wanted size over its current one, outside which it asks for another size.
const GROW: f32 = 1.5;
const SHRINK: f32 = 0.66;

/// Near plane of a face whose light gives none, the default of `light::virtual_size`.
const DEFAULT_NEAR: f32 = 0.1;

/// Shadows of a scene's local lights: one square of an atlas per face, sized as the engine sizes its maps.
///
/// A face is kept until the scene it casts from changes, and the frame's scheduler grants a few a frame, nearest first.
/// The faces stand in the world, so every view of the scene shares them.
pub(crate) struct LevelLightShadows {
  /// Atlases, held while a view casts the lights' shadows, and the texel bound in place of a missing one.
  maps: LightShadowMaps,
  none: wgpu::TextureView,
  /// Filtered comparison sampler of the atlas, lit where the stored reversed depth is no nearer.
  sampler: wgpu::Sampler,
  /// Whether a view casts the lights' shadows this frame.
  is_cast: bool,
  /// What the casting views' casters need of the atlases this frame.
  needs: LightShadowNeeds,
  allocator: ShadowTileAllocator,
  entries: HashMap<ProxyHandle<LightDescription>, LightShadowEntry>,
  /// Generation of the level's lights the entries' handles belong to (`LevelLights::get_generation`).
  lights: u64,
  frame: u64,
  /// Faces wanting a draw this frame, sorted by `FaceOrder` when they are offered.
  candidates: Vec<FaceCandidate>,
  /// Faces offered this frame.
  queue: Vec<FaceKey>,
  /// Count of pressing faces with no slot left this frame, owed the next; it marks the shadow culls as incomplete.
  deferred: usize,
  /// Faces this frame draws, as `prepare` readied them.
  due: Vec<FaceDue>,
  /// Record of the faces this frame draws, for `abandon_frame`.
  drawn: Vec<FaceDrawn>,
  /// Cameras of the faces, one for each face a frame may draw.
  views: Vec<ViewBinding>,
}

impl LevelLightShadows {
  /// Side of the light shadow atlas, in texels.
  pub(crate) const ATLAS_SIZE: u32 = 4096;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      maps: LightShadowMaps::new(Self::ATLAS_SIZE),
      none: LightShadowMaps::create_none(device),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("light shadow atlas"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::GreaterEqual),
        ..Default::default()
      }),
      is_cast: false,
      needs: LightShadowNeeds::default(),
      allocator: ShadowTileAllocator::new(Self::ATLAS_SIZE, LIGHT_SHADOW_MIN_SIZE),
      entries: HashMap::new(),
      lights: 0,
      frame: 0,
      candidates: Vec::new(),
      queue: Vec::new(),
      deferred: 0,
      due: Vec::new(),
      drawn: Vec::new(),
      views: (0..ShadowCulls::MOST_SLOTS)
        .map(|_| ViewBinding::new(device, view_layout))
        .collect(),
    }
  }

  /// Returns the atlas texels the lights' faces hold, and the total.
  pub(crate) fn get_atlas_use(&self) -> RenderPoolUse {
    RenderPoolUse {
      used: self.allocator.get_used().min(u64::from(u32::MAX)) as u32,
      capacity: Self::ATLAS_SIZE * Self::ATLAS_SIZE,
    }
  }

  /// Returns the atlases the lights sample with their comparison sampler; an empty texel stands in for a missing atlas.
  pub(crate) fn get_atlas(&self) -> LightShadowAtlas<'_> {
    LightShadowAtlas {
      view: self.maps.atlas.get().unwrap_or(&self.none),
      translucents: self.maps.translucents.get().unwrap_or(&self.none),
      sampler: &self.sampler,
    }
  }

  /// Makes the atlases a level with these `needs` will hold ahead on `workers`, for a level no view draws yet.
  pub(crate) fn stage_maps(&mut self, device: &wgpu::Device, workers: &LoadWorkers, needs: LightShadowNeeds) {
    self.maps.stage(device, workers, needs);
  }

  /// Registers a view casting the lights' shadows this frame, which keeps the atlases its scene may need.
  ///
  /// It counts what sways (`sway`) and the drawable kinds' `casters` wherever they stand, so no atlas is created when a
  /// light later comes into their reach.
  pub(crate) fn cast(&mut self, sway: &ShadowSway<'_>, casters: &[LightCasters]) {
    self.is_cast = true;
    self.needs.is_casting |= !casters.is_empty();
    self.needs.is_swaying |=
      sway.amplitude > 0.0 && (!sway.places.is_empty() || casters.iter().any(|casters| casters.lean > 0.0));
  }

  /// Marks a light as in view this frame, before any ask, so no ask evicts it.
  pub(crate) fn see(&mut self, handle: ProxyHandle<LightDescription>) {
    self.entries.entry(handle).or_default().seen = self.frame;
  }

  /// Starts a frame's asks.
  pub(crate) fn begin(&mut self) {
    // A set dropped without releasing its squares would fill the atlas until lights go unshadowed.
    debug_assert_eq!(
      self.allocator.get_used(),
      self.get_held(),
      "the atlas's squares in use are the lights' faces"
    );

    self.frame += 1;
    self.candidates.clear();
    self.queue.clear();
    self.needs = LightShadowNeeds::default();
    self.is_cast = false;
  }

  /// Returns the faces a light lights with this frame, or `None` until every one is drawn.
  pub(crate) fn get_set(&self, handle: ProxyHandle<LightDescription>) -> Option<&LightShadowSet> {
    self.entries.get(&handle)?.shown.as_ref().filter(|set| set.is_drawn())
  }

  /// Returns the share of a light its translucent casters take, zero until every face it lights with holds them.
  pub(crate) fn get_translucent_strength(&self, handle: ProxyHandle<LightDescription>) -> f32 {
    self
      .entries
      .get(&handle)
      .filter(|entry| {
        entry
          .shown
          .as_ref()
          .is_some_and(|set| set.faces.iter().all(|face| !face.casting.is_empty()))
      })
      .map_or(0.0, |entry| entry.casting_strength)
  }

  /// Marks the faces this frame drew as undrawn, for a frame that was not submitted; their lights wait for the redraw.
  pub(crate) fn abandon_frame(&mut self) {
    for FaceDrawn { handle, tile } in std::mem::take(&mut self.drawn) {
      let Some(entry) = self.entries.get_mut(&handle) else {
        continue;
      };

      for set in entry.shown.iter_mut().chain(entry.next.iter_mut()) {
        for face in set.faces.iter_mut().filter(|face| face.tile == tile) {
          face.drawn = None;
          face.drawn_static = None;
        }
      }
    }

    self.due.clear();
  }

  /// Releases every light's faces, for when the level's lights are replaced.
  pub(crate) fn forget_lights(&mut self) {
    self.entries.clear();
    self.drawn.clear();
    self.due.clear();
    self.allocator = ShadowTileAllocator::new(Self::ATLAS_SIZE, LIGHT_SHADOW_MIN_SIZE);
  }

  /// Releases the atlases with every light's faces, for when no view casts the lights' shadows.
  pub(crate) fn release_maps(&mut self) {
    if self.maps.atlas.is_made() {
      self.maps = LightShadowMaps::new(Self::ATLAS_SIZE);
      self.forget_lights();
    }
  }

  /// Returns the texels every light's faces hold, shown and next.
  fn get_held(&self) -> u64 {
    self
      .entries
      .values()
      .flat_map(|entry| entry.shown.iter().chain(entry.next.iter()))
      .flat_map(|set| set.faces.iter())
      .map(|face| u64::from(face.tile.size) * u64::from(face.tile.size))
      .sum()
  }

  /// Creates the atlases the scene may need while a view casts, and releases them with every light's faces once none
  /// does.
  fn hold_maps(&mut self, device: &wgpu::Device) {
    if self.is_cast {
      self.maps.hold(device, self.needs);
    } else {
      self.release_maps();
    }
  }
}

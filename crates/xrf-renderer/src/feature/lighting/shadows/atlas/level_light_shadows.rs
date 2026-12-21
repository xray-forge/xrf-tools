use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderPoolUse, StaticLayout};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

use crate::feature::lighting::shadows::atlas::light_face_rank::LightFaceRank;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::lighting::shadows::atlas::light_shadow_entry::LightShadowEntry;
use crate::feature::lighting::shadows::atlas::light_shadow_set::LightShadowSet;
use crate::feature::lighting::shadows::atlas::shadow_tile::ShadowTile;
use crate::feature::lighting::shadows::atlas::shadow_tile_allocator::ShadowTileAllocator;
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

/// Shadow faces offered at most in one frame, each a view of its own of the recording view's shadow culls; past it
/// only the faces a view that cut away sees, as many as the culls have slots (`ShadowCulls::MOST_SLOTS`).
const FACE_BUDGET: usize = SHADOW_CULL_VIEWS;

/// The passes that draw a frame's faces, as the timer names them; the view's shadow cull culls them with its other
/// views.
static FACE_PASSES: [&str; 3] = ["light shadows", "light shadow static", "light shadow translucent"];

/// Which of a light's two sets a face is of: the one it lights with, or the one drawn at another size to take its place.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum FaceSet {
  Shown,
  Next,
}

/// A face of a light: the light, which of its sets, which face.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct FaceKey {
  handle: ProxyHandle<LightDescription>,
  set: FaceSet,
  face: usize,
}

/// What orders the faces wanting a draw: in view before out of it, those holding nothing yet or changed under before
/// those moved or swaying (`is_current`), then by `by`: the nearest stale lights first, the others drawn longest ago.
#[derive(Clone, Copy, Debug)]
struct FaceOrder {
  is_away: bool,
  is_current: bool,
  by: LightFaceRank,
}

/// A face wanting a draw: what orders it, which face, the frames it may wait, none where it draws at once, and whether
/// it is offered past `FACE_BUDGET`.
#[derive(Clone, Copy, Debug)]
struct FaceCandidate {
  order: FaceOrder,
  key: FaceKey,
  wait_most: u32,
  /// Whether it is drawn this frame past `FACE_BUDGET`: stale in view of a view that cut away, holding nothing of a
  /// light in view it leaves unlit, or owed by a frame whose shadow culls had no slot left for it.
  is_pressing: bool,
}

/// A face this frame draws: its camera of `views`, its slot of the view's shadow culls, its square, how it is drawn and
/// the drawable kinds whose casters go into its translucent tile.
#[derive(Clone, Copy, Debug)]
struct FaceDue {
  view: usize,
  slot: u32,
  tile: ShadowTile,
  draw: FaceDraw,
  casting: DrawableKinds,
}

/// A light's face this frame draws, by its light and square.
#[derive(Clone, Copy, Debug)]
struct FaceDrawn {
  handle: ProxyHandle<LightDescription>,
  tile: ShadowTile,
}

/// A face due this frame as its passes take it: what it draws, and its draws of its range of the culled lists.
#[derive(Clone, Copy)]
struct FaceSlot {
  due: FaceDue,
  layouts: [StaticDrawParameters; StaticLayout::COUNT],
}

/// How a face due this frame is drawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FaceDraw {
  /// Every caster into its tile, cleared first: while nothing sways in its light.
  Whole,
  /// What stands still into its static tile, then the tile restored from it and the trees drawn over.
  Static,
  /// Its tile restored from its static tile and the trees drawn over.
  Swaying,
}

/// Milliseconds a texel of a face costs before the timer measured one.
const FACE_SEED: f32 = 7.6e-7;

/// Frames a face waits at most where the scene changed under it, which leaves its light wrong, or where it holds
/// nothing yet beside a set its light is lit by; and where it is drawn again only for what sways in it. A face whose
/// light moved waits none, as its shadow would trail the light, nor one holding nothing of a light in view it leaves
/// unlit.
const STALE_WAIT_MOST: u32 = 2;
const SWAY_WAIT_MOST: u32 = 8;

/// How far a light's wanted size may stray from the square it was asked at before it is asked at another.
const GROW: f32 = 1.5;
const SHRINK: f32 = 0.66;

/// Where a face's projection starts where the light gives none: `light::virtual_size`'s default.
const DEFAULT_NEAR: f32 = 0.1;

/// The local lights' shadows: a square of an atlas a face, sized as the engine sizes its maps, drawn once and kept
/// while the scene it casts from stays, a few faces a frame as the frame's scheduler grants them, the nearest first. A
/// scene's alone, beside its lights, whichever of its views asks: the faces stand in the world.
pub(crate) struct LevelLightShadows {
  /// The atlas, while a view casts the lights' shadows, and what is bound in its place while none does.
  atlas: Option<wgpu::TextureView>,
  none: wgpu::TextureView,
  /// Compares a depth with the atlas between four texels, lit where the stored depth, reversed, is no nearer.
  sampler: wgpu::Sampler,
  /// Whether a view cast the lights' shadows this frame.
  is_cast: bool,
  /// What stands still of the swaying lights' faces, tile for tile as the atlas, while any light asked for sways.
  statics: Option<wgpu::TextureView>,
  /// The drawable kinds' casters of the faces, tile for tile as the atlas, while any light asked for casts them: they
  /// take a share of its light, which the lookup weighs, as an atlas holds depth alone.
  translucents: Option<wgpu::TextureView>,
  /// Whether a light asked for this frame casts any drawable kind.
  is_casting: bool,
  /// Whether a light asked for this frame has anything swaying in its reach: trees, or what a drawable kind leans.
  is_swaying: bool,
  allocator: ShadowTileAllocator,
  entries: HashMap<ProxyHandle<LightDescription>, LightShadowEntry>,
  /// The reading of the level's lights whose handles the entries are kept by (`LevelLights::get_generation`).
  lights: u64,
  frame: u64,
  /// The faces wanting a draw this frame: stale ones first, nearest lights first, then the ones over what sways, drawn
  /// longest ago first.
  candidates: Vec<FaceCandidate>,
  /// The faces offered this frame.
  queue: Vec<FaceKey>,
  /// Pressing faces this frame had no slots left to offer, owed the next frame, which leave its shadow culls not whole.
  deferred: usize,
  /// The faces this frame draws, as `prepare` readied them.
  due: Vec<FaceDue>,
  /// The lights whose faces this frame draws, by their light and square.
  drawn: Vec<FaceDrawn>,
  /// A face's camera, one for each face a frame may draw.
  views: Vec<ViewBinding>,
}

impl LevelLightShadows {
  /// Texels the light shadow atlas is across.
  pub(crate) const ATLAS_SIZE: u32 = 4096;

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      atlas: None,
      none: Self::create_atlas(device, "light shadow atlas none", 1),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("light shadow atlas"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::GreaterEqual),
        ..Default::default()
      }),
      is_cast: false,
      statics: None,
      translucents: None,
      is_casting: false,
      is_swaying: false,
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

  /// Texels of the atlas the lights' faces hold, of its whole.
  pub(crate) fn get_atlas_use(&self) -> RenderPoolUse {
    RenderPoolUse {
      used: self.allocator.get_used().min(u64::from(u32::MAX)) as u32,
      capacity: Self::ATLAS_SIZE * Self::ATLAS_SIZE,
    }
  }

  /// The atlases the lights sample, or a texel of nothing for one not held, with the sampler comparing them.
  pub(crate) fn get_atlas(&self) -> LightShadowAtlas<'_> {
    LightShadowAtlas {
      view: self.atlas.as_ref().unwrap_or(&self.none),
      translucents: self.translucents.as_ref().unwrap_or(&self.none),
      sampler: &self.sampler,
    }
  }

  /// Takes a view casting the lights' shadows this frame, which holds the atlas.
  pub(crate) fn cast(&mut self) {
    self.is_cast = true;
  }

  /// Marks a light in view this frame before any view asks for faces, so no ask makes room from a light some view sees.
  pub(crate) fn see(&mut self, handle: ProxyHandle<LightDescription>) {
    self.entries.entry(handle).or_default().seen = self.frame;
  }

  /// Starts a frame's asks.
  pub(crate) fn begin(&mut self) {
    // A set dropped without its squares given back fills the atlas until lights go unshadowed, which no frame shows.
    debug_assert_eq!(
      self.allocator.get_used(),
      self.get_held(),
      "the atlas's squares in use are the lights' faces"
    );

    self.frame += 1;
    self.candidates.clear();
    self.queue.clear();
    self.is_swaying = false;
    self.is_casting = false;
    self.is_cast = false;
  }

  /// The faces a light lights with this frame, every one drawn, or none where it has none whole.
  pub(crate) fn get_set(&self, handle: ProxyHandle<LightDescription>) -> Option<&LightShadowSet> {
    self.entries.get(&handle)?.shown.as_ref().filter(|set| set.is_drawn())
  }

  /// The share of a light its translucent casters take where they shadow it, none until every face it lights with holds
  /// them.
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

  /// Forgets that the faces this frame drew were drawn, where its frame was not submitted: each draws again, and its
  /// light waits for it.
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

  /// Lets every light's faces go, for lights that replace them: each light asked for after takes faces anew.
  pub(crate) fn forget_lights(&mut self) {
    self.entries.clear();
    self.drawn.clear();
    self.due.clear();
    self.allocator = ShadowTileAllocator::new(Self::ATLAS_SIZE, LIGHT_SHADOW_MIN_SIZE);
  }

  /// Texels every light's faces hold, shown and next.
  fn get_held(&self) -> u64 {
    self
      .entries
      .values()
      .flat_map(|entry| entry.shown.iter().chain(entry.next.iter()))
      .flat_map(|set| set.faces.iter())
      .map(|face| u64::from(face.tile.size) * u64::from(face.tile.size))
      .sum()
  }

  /// Makes the atlas while a view casts the lights' shadows, and lets it go, with every light's faces, once none does.
  fn hold_atlas(&mut self, device: &wgpu::Device) {
    match (self.is_cast, self.atlas.is_some()) {
      (true, false) => {
        self.atlas = Some(Self::create_atlas(device, "light shadow atlas", Self::ATLAS_SIZE));
      }
      (false, true) => {
        self.atlas = None;
        self.statics = None;
        self.translucents = None;
        self.entries.clear();
        self.allocator = ShadowTileAllocator::new(Self::ATLAS_SIZE, LIGHT_SHADOW_MIN_SIZE);
      }
      _ => {}
    }
  }

  /// Makes the static atlas while a light asked for this frame sways, and lets it go, with every face's static tile,
  /// once none does.
  fn hold_statics(&mut self, device: &wgpu::Device) {
    match (self.is_swaying, self.statics.is_some()) {
      (true, false) => {
        self.statics = Some(Self::create_atlas(
          device,
          "light shadow static atlas",
          Self::ATLAS_SIZE,
        ));
      }
      (false, true) => {
        self.statics = None;

        for set in self
          .entries
          .values_mut()
          .flat_map(|entry| entry.shown.iter_mut().chain(entry.next.iter_mut()))
        {
          set.faces.iter_mut().for_each(|face| face.drawn_static = None);
        }
      }
      _ => {}
    }
  }

  /// Makes the translucent atlas while a light asked for this frame casts any drawable kind, and lets it go, with what
  /// every face holds of it, once none does.
  fn hold_translucents(&mut self, device: &wgpu::Device) {
    match (self.is_casting, self.translucents.is_some()) {
      (true, false) => {
        self.translucents = Some(Self::create_atlas(
          device,
          "light shadow translucent atlas",
          Self::ATLAS_SIZE,
        ));
      }
      (false, true) => {
        self.translucents = None;

        for set in self
          .entries
          .values_mut()
          .flat_map(|entry| entry.shown.iter_mut().chain(entry.next.iter_mut()))
        {
          set
            .faces
            .iter_mut()
            .for_each(|face| face.casting = DrawableKinds::default());
        }
      }
      _ => {}
    }
  }

  /// A depth atlas `size` texels a side the faces are drawn into and the lights sample.
  fn create_atlas(device: &wgpu::Device, label: &'static str, size: u32) -> wgpu::TextureView {
    device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
          width: size,
          height: size,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&Default::default())
  }
}

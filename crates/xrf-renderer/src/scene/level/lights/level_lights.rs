use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_math::{EPS_L, Vector3d};
use xrf_renderer_core::{ProxyHandle, ProxyStore};
use xrf_visual::{LightAnimatorDescription, LightDescription, LightSource, LightVolumetric, LightsDescription};

use crate::camera::camera_frustum::CameraFrustum;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::host::render_asset_source::RenderAssetSource;
use crate::host::world::render_motion_pose::RenderMotionPose;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::level::lights::asks::light_asks::LightAsks;
use crate::scene::level::lights::asks::light_gates::LightGates;
use crate::scene::level::lights::asks::light_in_view::{LightFades, LightInView};
use crate::scene::level::lights::asks::light_key::LightKey;
use crate::scene::level::lights::asks::lights_frame::LightsFrame;
use crate::scene::level::lights::placed_light_proxy::PlacedLightProxy;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

mod level_lights_records;

/// Metres from the eye to a shadowed light's reach within which, out of view, its faces are kept ready for a turn, and
/// how many such lights are.
const WARM_REACH: f32 = 3.0;
const WARM_MOST: usize = 8;

/// What a light's falloff reaches zero at, a share of its range: `L_R` (`r3_rendertarget_accum_point.cpp`).
const FALLOFF_RANGE: f32 = 0.95;

/// The noise breaking the shafts (`s_noise`), and the projector Monolith draws every light's shafts through
/// (`s_accum_volume`, `r4_rendertarget.cpp`), which a point's faces and a spot without its own take in OpenXRay too.
const VOLUME_NOISE: &str = "fx\\fx_noise";
const VOLUME_PROJECTOR: &str = "lights\\lights_spot01";

/// `VOLUMETRIC_SLICES`: the slices the engines' buffer holds, of which a light's shafts draw some.
const VOLUME_SLICES: u32 = 100;

/// `fDensity`: what one slice of a light's shafts adds of its light, as `volumetric_lights.wgsl` holds it too.
const VOLUME_DENSITY: f32 = 1.0 / 40.0;

/// The engine's own shaft quality, intensity and distance for a light whose owner sets none (`light::light`).
const VOLUME_DEFAULTS: LightVolumetric = LightVolumetric {
  is_asked: false,
  quality: 1.0,
  intensity: 1.0,
  distance: 1.0,
};

/// OpenXRay's fewest slices a light's shafts draw (`_max(10, iNumSlices)`).
const VOLUME_FEWEST_SLICES: u32 = 10;

/// Monolith's `ps_ssfx_volumetric` as it ships, which forces every light's shafts on: their intensity and quality, its
/// slices a quality (`24 * fQuality`), and the most a quality draws (`24 * 5`), which its depth is stretched by.
const MONOLITH_INTENSITY: f32 = 1.0;
const MONOLITH_QUALITY: f32 = 3.0;
const MONOLITH_SLICES_PER_QUALITY: f32 = 24.0;
const MONOLITH_MOST_SLICES: f32 = 120.0;

/// Metres from the eye Monolith's shafts start fading at, and the share of their intensity a metre past it takes.
const MONOLITH_FADE_START: f32 = 20.0;
const MONOLITH_FADE_RATE: f32 = 0.01;

/// What Monolith scales an omni part's shafts by (`IntensityMod`).
const MONOLITH_PART_INTENSITY: f32 = 0.2;

/// A level's local lights: read once on a loader thread, moved by their motions, and each frame the nearest in a view
/// written out into its `LightsFeature` in its view space, animated as the engine animates them, for the lights pass to
/// bin and accumulate. The lights the world places beside them are picked and written alike, unshadowed. What they cast
/// stands beside them (`LevelLightShadows`).
pub(crate) struct LevelLights {
  /// The level's lights, each reached by the handle it was added under.
  lights: ProxyStore<LightDescription>,
  /// Raised whenever the level's lights are taken anew, their handles handed out again from the first.
  generation: u64,
  /// The lights the world placed, by the handles it allocated; a level's lights taken anew leave them standing.
  placed: ProxyStore<PlacedLightProxy>,
  /// Those a motion carries, which move each frame.
  moving: Vec<ProxyHandle<LightDescription>>,
  /// The animations replacing lights' colours, by the index a light names.
  animators: Vec<LightAnimatorDescription>,
  /// Each projector's texture slot, by its index among the description's projectors.
  projectors: Vec<u32>,
  /// The slots of the shafts' noise and of the projector Monolith draws them through.
  volume_textures: (u32, u32),
  /// Every texture slot they sample: the projectors, and the noise and projector of the shafts.
  texture_slots: BTreeSet<u32>,
  /// Where the level's campfires burn, by their idle lights' `x` and `z`.
  fires: Vec<Vec2>,
}

impl LevelLights {
  pub(crate) fn new() -> Self {
    Self {
      lights: ProxyStore::new(),
      generation: 0,
      placed: ProxyStore::new(),
      moving: Vec::new(),
      animators: Vec::new(),
      projectors: Vec::new(),
      volume_textures: (TextureCache::MISSING_SLOT, TextureCache::MISSING_SLOT),
      texture_slots: BTreeSet::new(),
      fires: Vec::new(),
    }
  }

  /// The texture slots its lights and their shafts sample, none before its lights are read.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.texture_slots.iter().copied()
  }

  /// Where the level's campfires burn, lit or out, by `x` and `z`.
  pub(crate) fn get_fires(&self) -> &[Vec2] {
    &self.fires
  }

  /// Which reading of the level's lights its handles name: what is keyed by one is let go where this moves.
  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// The level light under `handle`, while it stands and asks for shadows.
  pub(crate) fn get_shadowed(&self, handle: ProxyHandle<LightDescription>) -> Option<&LightDescription> {
    self.lights.get(handle).filter(|light| light.is_shadowed)
  }

  /// Takes a level's lights in place of any it held, asking for every projector they name and for their shafts' textures.
  pub(crate) fn add_lights(
    &mut self,
    lights: LightsDescription,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    let sampled: &mut BTreeSet<u32> = &mut self.texture_slots;

    sampled.clear();
    self.projectors = lights
      .projectors
      .iter()
      .map(|reference| textures.request(reference, TextureRole::Projector, source, sampled))
      .collect();
    self.volume_textures = (
      textures.request(VOLUME_NOISE, TextureRole::Projector, source, sampled),
      textures.request(VOLUME_PROJECTOR, TextureRole::Projector, source, sampled),
    );
    log::info!("Native viewport lights {} local lights", lights.lights.len());
    self.animators = lights.animators;
    self.lights = ProxyStore::new();
    self.generation += 1;
    self.moving.clear();
    self.fires.clear();

    for light in lights.lights {
      let is_moving: bool = light.source.get_motion().is_some();

      if light.source.get_campfire().is_some() {
        self.fires.push(Vec2::new(light.position.x, light.position.z));
      }

      let handle: ProxyHandle<LightDescription> = self.lights.add(light);

      if is_moving {
        self.moving.push(handle);
      }
    }
  }

  /// Places or replaces a light the world placed under `handle`, unshadowed whatever it asks.
  pub(crate) fn set_placed(&mut self, handle: ProxyHandle<PlacedLightProxy>, light: LightDescription) {
    let light: LightDescription = LightDescription {
      is_shadowed: false,
      ..light
    };

    if let Some(placed) = self.placed.get_mut(handle) {
      placed.light = light;
    } else if self.placed.is_held(handle) {
      log::warn!("The placed light {handle:?} is held by another");
    } else {
      self.placed.insert(handle, PlacedLightProxy { light });
    }
  }

  /// Takes out a light the world placed; nothing for one gone.
  pub(crate) fn remove_placed(&mut self, handle: ProxyHandle<PlacedLightProxy>) {
    self.placed.remove(handle);
  }

  /// The light `key` names, while it stands.
  fn get(&self, key: LightKey) -> Option<&LightDescription> {
    match key {
      LightKey::Level(handle) => self.lights.get(handle),
      LightKey::Placed(handle) => self.placed.get(handle).map(|placed| &placed.light),
    }
  }

  /// Picks the lights a view sees this frame by its camera and settings, nearest first, as many as its records hold, and
  /// the shadowed ones out of view the eye stands near, kept ready, each as far as `gates` lets it show: what the view
  /// asks of them, settled with every other view's (`LevelLightShadows::settle`) before the view writes its lights
  /// (`write`).
  pub(crate) fn pick(&self, frame: LightsFrame, gates: LightGates<'_>) -> LightAsks {
    let (mut in_view, mut ready): (Vec<LightInView>, Vec<LightInView>) = if frame.settings.is_enabled {
      let mut in_view: Vec<LightInView> = self.collect_in_view(&frame, gates);

      in_view.sort_by(|a, b| a.distance.total_cmp(&b.distance));
      in_view.into_iter().partition(|it| it.is_seen)
    } else {
      (Vec::new(), Vec::new())
    };
    let excess: u32 = in_view.len().saturating_sub(LightsFeature::MAX_LIGHTS) as u32;

    in_view.truncate(LightsFeature::MAX_LIGHTS);
    ready.truncate(WARM_MOST);

    LightAsks {
      frame,
      forward: -frame.camera.view.inverse().z_axis.truncate(),
      in_view,
      ready,
      excess,
    }
  }

  /// The lights a view sees this frame, by its camera and settings: in its frustum, or, out of it, a shadowed one the
  /// eye stands near, its faces kept ready for a turn; each with its fades by the cull's levels of detail and its
  /// campfire's share; none a campfire or a torrid zone has put out, nor a detector-hidden artefact's unless `gates`
  /// lights them.
  fn collect_in_view(&self, frame: &LightsFrame, gates: LightGates<'_>) -> Vec<LightInView> {
    let LightsFrame {
      camera, settings, lod, ..
    } = *frame;
    let is_shadowing: bool = frame.is_shadowing();
    let frustum: CameraFrustum = camera.get_frustum();
    let eye: Vec3 = camera.position;

    self
      .lights
      .iter()
      .map(|(handle, light)| (LightKey::Level(handle), light))
      .chain(
        self
          .placed
          .iter()
          .map(|(handle, placed)| (LightKey::Placed(handle), &placed.light)),
      )
      .filter(|(_, light)| settings.is_level_lights || light.source != LightSource::Level)
      .filter(|(_, light)| gates.is_detector_hidden_lit || !light.source.is_detector_hidden())
      // A torrid zone's idle light: out while its zone runs slow (`o_switch_2_slow`), as the world switched it.
      .filter(|(_, light)| {
        light
          .source
          .get_slow_mode_zone()
          .is_none_or(|id| !gates.slow_zones.contains(&id))
      })
      .filter_map(|(key, light)| {
        // A campfire's idle light: out while it is, faded over a turn (`UpdateWorkload`).
        let share: f32 = light
          .source
          .get_campfire()
          .map_or(1.0, |id| gates.campfire_shares.get(&id).copied().unwrap_or(1.0));

        if share <= 0.0 {
          return None;
        }

        let basis: LightBasis = LightBasis::of(light);
        let bound: Vec4 = basis.get_bound(light);
        let is_visible: bool = frustum.reaches(bound);

        let distance: f32 = (eye.distance(bound.truncate()) - bound.w).max(0.0);

        // Out of view, only a shadowed light the eye stands near is kept, its faces ready for a turn.
        if !is_visible && !(is_shadowing && light.is_shadowed && distance <= WARM_REACH) {
          return None;
        }

        let fades: LightFades = if is_shadowing && light.is_shadowed {
          LightFades::of(light, &basis, eye, lod)
        } else {
          LightFades::WHOLE
        };

        // `light::get_LOD`: a shadowed light is drawn at all only past `EPS_L`.
        (fades.shown > EPS_L).then_some(LightInView {
          distance,
          is_seen: is_visible,
          key,
          basis,
          bound,
          fades,
          share,
        })
      })
      .collect()
  }

  /// Starts a scene's frame: stands each light its motion carries.
  pub(crate) fn begin_frame(&mut self, motions: &HashMap<String, RenderMotionPose>) {
    self.move_lights(motions);
  }

  /// Stands each light a motion carries `height` over where the motion has its zone this frame (`UpdateIdleLight`);
  /// one whose motion is still read stays where its zone spawned.
  fn move_lights(&mut self, motions: &HashMap<String, RenderMotionPose>) {
    for handle in &self.moving {
      let Some(motion) = self
        .lights
        .get(*handle)
        .and_then(|light| light.source.get_motion().cloned())
      else {
        continue;
      };
      let Some(pose) = motions.get(&motion.name) else {
        continue;
      };
      let at: Vec3 = pose.transform.w_axis.truncate();

      // Lights stand in renderer space, which mirrors the engine's z.
      if let Some(light) = self.lights.get_mut(*handle) {
        light.position = Vector3d::new(at.x, at.y + motion.height, -at.z);
      }
    }
  }
}

/// A shadowed light's shafts as the view's engine gives them out this frame.
#[derive(Clone, Copy)]
pub(crate) struct LightShafts {
  is_spot: bool,
  /// The slices drawn, a point's widened by √2 for its faces.
  slices: u32,
  /// The share of the buffer the volume's depth is stretched over.
  quality: f32,
  /// The colour's scale.
  intensity: f32,
  /// How far towards the light its sphere is pulled.
  distance: f32,
  /// The sphere the slices fill, in the world.
  sphere: Vec4,
}

impl LightShafts {
  /// What a metre of the shafts adds of the light where all of it reaches: the slices standing within the sphere over
  /// its depth, spaced by the buffer's steps over the depth the quality stretches (`vs_volumetric_light`), each adding
  /// `VOLUME_DENSITY` at the colour's scale; the distance shrinks the sphere and scales the colour alike, so it falls
  /// out.
  pub(crate) fn get_density(&self) -> f32 {
    (VOLUME_SLICES - 1) as f32 * self.quality * VOLUME_DENSITY * self.intensity / (2.0 * self.sphere.w).max(EPS_L)
  }
}

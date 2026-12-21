use std::sync::Arc;

use xrf_collections::{BTreeSet, HashMap};
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderAssetSource, RenderMotionPose, RenderPlacedLight};
use xrf_renderer_core::{ProxyHandle, ProxyStore};
use xrf_visual::{LightAnimatorDescription, LightDescription, LightsDescription};

use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::light_volume_textures::LightVolumeTextures;
use crate::scene::level::lights::placed_light_proxy::PlacedLightProxy;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// The noise breaking the shafts (`s_noise`), and the projector the extended engine draws every light's shafts
/// through (`s_accum_volume`, `r4_rendertarget.cpp`), which a point's faces and a spot without its own take on the
/// vanilla engine too.
const VOLUME_NOISE: &str = "fx\\fx_noise";
const VOLUME_PROJECTOR: &str = "lights\\lights_spot01";

/// A level's local lights: read once on a loader thread and moved by their motions, and the lights the world places beside
/// them, which are unshadowed. Each frame a view picks those it sees (`LightAsks::pick`) and writes them out for its
/// passes (`LightsFeature::write_lights`); what they cast stands beside them (`LevelLightShadows`).
pub(crate) struct LevelLights {
  /// The level's lights, each reached by the handle it was added under.
  lights: ProxyStore<LightDescription>,
  /// Raised whenever the level's lights are taken anew, their handles handed out again from the first.
  generation: u64,
  /// The lights the world placed, by the handles it allocated; a level's lights taken anew leave them standing.
  placed: ProxyStore<PlacedLightProxy, RenderPlacedLight>,
  /// Those a motion carries, which move each frame.
  moving: Vec<ProxyHandle<LightDescription>>,
  /// The animations replacing lights' colours, by the index a light names.
  animators: Vec<LightAnimatorDescription>,
  /// Each projector's texture slot, by its index among the description's projectors.
  projectors: Vec<u32>,
  volume_textures: LightVolumeTextures,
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
      volume_textures: LightVolumeTextures::default(),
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
    self.volume_textures = LightVolumeTextures {
      noise: textures.request(VOLUME_NOISE, TextureRole::Projector, source, sampled),
      projector: textures.request(VOLUME_PROJECTOR, TextureRole::Projector, source, sampled),
    };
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
  pub(crate) fn set_placed(&mut self, handle: ProxyHandle<RenderPlacedLight>, light: LightDescription) {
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
  pub(crate) fn remove_placed(&mut self, handle: ProxyHandle<RenderPlacedLight>) {
    self.placed.remove(handle);
  }

  /// The animations replacing lights' colours, by the index a light names.
  pub(crate) fn get_animators(&self) -> &[LightAnimatorDescription] {
    &self.animators
  }

  /// Each projector's texture slot, by the index a light names.
  pub(crate) fn get_projectors(&self) -> &[u32] {
    &self.projectors
  }

  /// The slots of the shafts' noise and of the projector the extended engine draws them through.
  pub(crate) fn get_volume_textures(&self) -> LightVolumeTextures {
    self.volume_textures
  }

  /// Every light standing, the level's own and then the placed.
  pub(crate) fn list(&self) -> impl Iterator<Item = (LightKey, &LightDescription)> {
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
  }

  /// The light `key` names, while it stands; none for one that is the view's rather than the scene's.
  pub(crate) fn get(&self, key: LightKey) -> Option<&LightDescription> {
    match key {
      LightKey::Level(handle) => self.lights.get(handle),
      LightKey::Placed(handle) => self.placed.get(handle).map(|placed| &placed.light),
      LightKey::Directional(_) => None,
    }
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

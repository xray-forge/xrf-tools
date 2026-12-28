use std::sync::Arc;

use xrf_collections::{BTreeSet, HashMap};
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderAssetSource, RenderMotionPose, RenderPlacedLight};
use xrf_renderer_core::{ProxyHandle, ProxyStore};
use xrf_visual::{LightAnimatorDescription, LightDescription, LightsDescription};

use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::placed_light_proxy::PlacedLightProxy;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Local lights of a level, moved by their motions, and the unshadowed lights the world places beside them.
///
/// Each frame a view picks the lights it sees (`LightAsks::pick`) and writes them for its passes
/// (`LightsFeature::write_lights`). Their shadows are in `LevelLightShadows`.
pub(crate) struct LevelLights {
  /// The level's own lights.
  lights: ProxyStore<LightDescription>,
  /// Counter raised when the level's lights are replaced, which reuses their handles from the first.
  generation: u64,
  /// Lights the world placed, by the handles it allocated; replacing the level's lights keeps them.
  placed: ProxyStore<PlacedLightProxy, RenderPlacedLight>,
  /// Lights moved by a motion each frame.
  moving: Vec<ProxyHandle<LightDescription>>,
  /// Colour animations, by the index a light names.
  animators: Vec<LightAnimatorDescription>,
  /// Texture slot of each projector, by the index a light names.
  projectors: Vec<u32>,
  /// Every texture slot the lights sample, those of their projectors.
  texture_slots: BTreeSet<u32>,
  /// Positions of the campfires, as `x` and `z` of their idle lights.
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
      texture_slots: BTreeSet::new(),
      fires: Vec::new(),
    }
  }

  /// Returns the texture slots the lights sample, none before the lights are read.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.texture_slots.iter().copied()
  }

  /// Returns the `x` and `z` of the campfires, lit or out.
  pub(crate) fn get_fires(&self) -> &[Vec2] {
    &self.fires
  }

  /// Returns the counter raised when the level's lights are replaced, which makes every light handle stale.
  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Returns the level light under `handle`, if it exists and casts shadows.
  pub(crate) fn get_shadowed(&self, handle: ProxyHandle<LightDescription>) -> Option<&LightDescription> {
    self.lights.get(handle).filter(|light| light.is_shadowed)
  }

  /// Replaces the level's lights and requests their projectors.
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

  /// Places or replaces a world light under `handle`, always unshadowed.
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

  /// Removes a light the world placed; does nothing if it is gone.
  pub(crate) fn remove_placed(&mut self, handle: ProxyHandle<RenderPlacedLight>) {
    self.placed.remove(handle);
  }

  /// Returns the colour animations, by the index a light names.
  pub(crate) fn get_animators(&self) -> &[LightAnimatorDescription] {
    &self.animators
  }

  /// Returns the texture slot of each projector, by the index a light names.
  pub(crate) fn get_projectors(&self) -> &[u32] {
    &self.projectors
  }

  /// Returns every light, the level's own and then the placed ones.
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

  /// Returns the light under `key`, or `None` when it is gone or belongs to the view rather than the scene.
  pub(crate) fn get(&self, key: LightKey) -> Option<&LightDescription> {
    match key {
      LightKey::Level(handle) => self.lights.get(handle),
      LightKey::Placed(handle) => self.placed.get(handle).map(|placed| &placed.light),
      LightKey::Directional(_) => None,
    }
  }

  /// Starts a frame by moving the lights their motions carry.
  pub(crate) fn begin_frame(&mut self, motions: &HashMap<String, RenderMotionPose>) {
    self.move_lights(motions);
  }

  /// Moves each carried light to `height` above its zone's position this frame (`UpdateIdleLight`). A light whose
  /// motion is still loading stays where its zone spawned.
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

      // Lights are in renderer space, which mirrors the engine's z.
      if let Some(light) = self.lights.get_mut(*handle) {
        light.position = Vector3d::new(at.x, at.y + motion.height, -at.z);
      }
    }
  }
}

use std::sync::Arc;

use xrf_collections::{BTreeSet, HashMap};
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderAssetSource, RenderMotionPose, RenderPlacedLight};
use xrf_renderer_core::{ProxyHandle, ProxyStore};
use xrf_visual::LightDescription;

use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::light_proxy::LightProxy;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Local lights of a level, moved by their motions, and the lights the world places beside them.
///
/// Each frame a view picks the lights it sees (`LightAsks::pick`) and writes them for its passes
/// (`LightsFeature::write_lights`). Their shadows are in `LevelLightShadows`.
pub struct LevelLights {
  /// The level's own lights.
  lights: ProxyStore<LightProxy, LightDescription>,
  /// Counter raised when the level's lights are replaced, which reuses their handles from the first.
  generation: u64,
  /// Lights the world placed, by the handles it allocated; replacing the level's lights keeps them.
  placed: ProxyStore<LightProxy, RenderPlacedLight>,
  /// Lights moved by a motion each frame.
  moving: Vec<ProxyHandle<LightDescription>>,
  /// Positions of the campfires, as `x` and `z` of their idle lights.
  fires: Vec<Vec2>,
}

impl Default for LevelLights {
  fn default() -> Self {
    Self::new()
  }
}

impl LevelLights {
  pub fn new() -> Self {
    Self {
      lights: ProxyStore::new(),
      generation: 0,
      placed: ProxyStore::new(),
      moving: Vec::new(),
      fires: Vec::new(),
    }
  }

  /// Returns the texture slots the lights sample, those of their projectors.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .lights
      .as_slice()
      .iter()
      .chain(self.placed.as_slice())
      .filter_map(|proxy| proxy.projector)
      .filter(|slot| *slot != TextureCache::MISSING_SLOT)
  }

  /// Returns the `x` and `z` of the campfires, lit or out.
  pub fn get_fires(&self) -> &[Vec2] {
    &self.fires
  }

  /// Returns the counter raised when the level's lights are replaced, which makes the handles of the old ones stale.
  pub fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Returns the light under `key`, if the scene has it and it casts shadows.
  pub fn get_shadowed(&self, key: LightKey) -> Option<&LightDescription> {
    self.get(key).filter(|light| light.is_shadowed)
  }

  /// Returns a light with its projector requested through `textures`.
  fn create_proxy(
    light: LightDescription,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) -> LightProxy {
    LightProxy {
      projector: light
        .projector
        .as_deref()
        .map(|reference| textures.request(reference, TextureRole::Projector, source, &mut BTreeSet::new())),
      light,
    }
  }

  /// Replaces the level's lights and requests their projectors.
  pub fn add_lights(
    &mut self,
    lights: Vec<LightDescription>,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    log::info!("Native viewport lights {} local lights", lights.len());
    self.lights = ProxyStore::new();
    self.generation += 1;
    self.moving.clear();
    self.fires.clear();

    for light in lights {
      let is_moving: bool = light.source.get_motion().is_some();

      if light.source.get_campfire().is_some() {
        self.fires.push(Vec2::new(light.position.x, light.position.z));
      }

      let handle: ProxyHandle<LightDescription> = self.lights.add(Self::create_proxy(light, textures, source));

      if is_moving {
        self.moving.push(handle);
      }
    }
  }

  /// Places or replaces a world light under `handle`, and requests its projector.
  pub fn set_placed(
    &mut self,
    handle: ProxyHandle<RenderPlacedLight>,
    light: LightDescription,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    let light: LightProxy = Self::create_proxy(light, textures, source);

    if let Some(placed) = self.placed.get_mut(handle) {
      *placed = light;
    } else if self.placed.is_held(handle) {
      log::warn!("The placed light {handle:?} is held by another");
    } else {
      self.placed.insert(handle, light);
    }
  }

  /// Removes a light the world placed; does nothing if it is gone.
  pub fn remove_placed(&mut self, handle: ProxyHandle<RenderPlacedLight>) {
    self.placed.remove(handle);
  }

  /// Returns the texture slot of the projector of the light under `key`; `None` without one.
  pub fn get_projector(&self, key: LightKey) -> Option<u32> {
    self.get_proxy(key)?.projector
  }

  /// Returns every light, the level's own and then the placed ones.
  pub fn list(&self) -> impl Iterator<Item = (LightKey, &LightDescription)> {
    self
      .lights
      .iter()
      .map(|(handle, proxy)| (LightKey::Level(handle), &proxy.light))
      .chain(
        self
          .placed
          .iter()
          .map(|(handle, proxy)| (LightKey::Placed(handle), &proxy.light)),
      )
  }

  /// Returns the light under `key`, or `None` when it is gone or belongs to the view rather than the scene.
  pub fn get(&self, key: LightKey) -> Option<&LightDescription> {
    self.get_proxy(key).map(|proxy| &proxy.light)
  }

  fn get_proxy(&self, key: LightKey) -> Option<&LightProxy> {
    match key {
      LightKey::Level(handle) => self.lights.get(handle),
      LightKey::Placed(handle) => self.placed.get(handle),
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
        .and_then(|proxy| proxy.light.source.get_motion().cloned())
      else {
        continue;
      };
      let Some(pose) = motions.get(&motion.name) else {
        continue;
      };
      let at: Vec3 = pose.transform.w_axis.truncate();

      // Lights are in renderer space, which mirrors the engine's z.
      if let Some(LightProxy { light, .. }) = self.lights.get_mut(*handle) {
        light.position = Vector3d::new(at.x, at.y + motion.height, -at.z);
      }
    }
  }
}

use std::sync::Arc;

use xrf_collections::{BTreeSet, HashMap};
use xrf_renderer_contract::{RenderAssetSource, RenderLight, RenderLightState, RenderPlacedLight};
use xrf_renderer_core::{ProxyHandle, ProxyStore};

use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::light_proxy::LightProxy;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Local lights the world placed in a level, and how this frame draws those that differ from it.
///
/// Each frame a view picks the lights it sees (`LightAsks::pick`) and writes them for its passes
/// (`LightsFeature::write_lights`). Their shadows are in `LevelLightShadows`.
#[derive(Default)]
pub struct LevelLights {
  /// Lights by the handles the world allocated.
  lights: ProxyStore<LightProxy, RenderPlacedLight>,
  states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState>,
}

impl LevelLights {
  pub fn new() -> Self {
    Self::default()
  }

  /// Returns the texture slots the lights sample, those of their projectors.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .lights
      .as_slice()
      .iter()
      .filter_map(|proxy| proxy.projector)
      .filter(|slot| *slot != TextureCache::MISSING_SLOT)
  }

  /// Returns the light under `key`, if the scene has it and it casts shadows.
  pub fn get_shadowed(&self, key: LightKey) -> Option<&RenderLight> {
    self.get(key).filter(|light| light.is_shadowed)
  }

  /// Places or replaces a light under `handle`, and requests its projector through `textures`.
  pub fn set_light(
    &mut self,
    handle: ProxyHandle<RenderPlacedLight>,
    light: RenderLight,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
  ) {
    let proxy: LightProxy = LightProxy {
      projector: light
        .spot
        .as_ref()
        .and_then(|spot| spot.projector.as_deref())
        .map(|reference| textures.request(reference, TextureRole::Projector, source, &mut BTreeSet::new())),
      light,
    };

    if let Some(placed) = self.lights.get_mut(handle) {
      *placed = proxy;
    } else if self.lights.is_held(handle) {
      log::warn!("The light {handle:?} is held by another");
    } else {
      self.lights.insert(handle, proxy);
    }
  }

  /// Removes a light; does nothing if it is gone.
  pub fn remove_light(&mut self, handle: ProxyHandle<RenderPlacedLight>) {
    self.lights.remove(handle);
  }

  /// Draws the lights as `states` have them from this frame on, and those left out as they are placed.
  pub fn set_states(&mut self, states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState>) {
    self.states = states;
  }

  /// Returns the texture slot of the projector of the light under `key`; `None` without one.
  pub fn get_projector(&self, key: LightKey) -> Option<u32> {
    self.get_proxy(key)?.projector
  }

  /// Returns every light by its key.
  pub fn list(&self) -> impl Iterator<Item = (LightKey, &RenderLight)> {
    self
      .lights
      .iter()
      .map(|(handle, proxy)| (LightKey::Placed(handle), &proxy.light))
  }

  /// Returns how this frame draws the light under `key`, or `None` for one it draws as placed.
  pub fn get_state(&self, key: LightKey) -> Option<RenderLightState> {
    match key {
      LightKey::Placed(handle) => self.states.get(&handle).copied(),
      LightKey::Directional(_) => None,
    }
  }

  /// Returns the light under `key`, or `None` when it is gone or belongs to the view rather than the scene.
  pub fn get(&self, key: LightKey) -> Option<&RenderLight> {
    self.get_proxy(key).map(|proxy| &proxy.light)
  }

  fn get_proxy(&self, key: LightKey) -> Option<&LightProxy> {
    match key {
      LightKey::Placed(handle) => self.lights.get(handle),
      LightKey::Directional(_) => None,
    }
  }
}

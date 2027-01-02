use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLight, RenderLightSpot, RenderLightState, RenderPlacedLight, RenderTextureGroup,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};

use crate::fixtures::test_context::create_test_context;
use crate::fixtures::test_light::{create_point_light, create_spot_light};
use crate::fixtures::test_source::EmptySource;
use crate::fixtures::test_workers::create_workers;
use crate::scene::level::lights::light_key::LightKey;
use crate::scene::level::lights::scene_lights::SceneLights;
use crate::scene::streaming_pool::StreamingPool;
use crate::scene::texture::texture_cache::TextureCache;

fn projecting(projector: &str) -> RenderLight {
  let light: RenderLight = create_spot_light(5.0, 1.0);

  RenderLight {
    is_shadowed: true,
    spot: light.spot.map(|spot| RenderLightSpot {
      projector: Some(Arc::from(projector)),
      ..spot
    }),
    ..light
  }
}

// The cache frees every slot no scene lists, so one left out would be given to another texture.
#[test]
fn lists_every_texture_its_lights_sample() {
  let Some(context) = create_test_context("to ask for textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut handles: ProxyAllocator<RenderPlacedLight> = ProxyAllocator::new();
  let mut lights: SceneLights = SceneLights::new();

  assert_eq!(
    lights.list_texture_slots().count(),
    0,
    "nothing is asked for before the lights are placed"
  );

  for projector in ["lights\\lights_lamp", "lights\\lights_wall"] {
    lights.set_light(handles.allocate(), projecting(projector), &mut textures, &source);
  }

  textures.retain(
    &lights.list_texture_slots().collect::<HashSet<u32>>(),
    &mut StreamingPool::new("textures"),
    true,
  );

  let mut sampled: Vec<String> = textures
    .describe(
      &lights.list_texture_slots().collect::<Vec<u32>>(),
      RenderTextureGroup::Surfaces,
    )
    .into_iter()
    .map(|texture| texture.reference)
    .collect();

  sampled.sort_unstable();
  assert_eq!(sampled, ["lights\\lights_lamp", "lights\\lights_wall"]);
}

#[test]
fn gives_a_light_its_shadow_and_projector_until_it_is_removed() {
  let Some(context) = create_test_context("to ask for a texture on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut lights: SceneLights = SceneLights::new();
  let handle: ProxyHandle<RenderPlacedLight> = ProxyAllocator::new().allocate();
  let key: LightKey = LightKey::Placed(handle);

  lights.set_light(handle, projecting("lights\\lights_lamp"), &mut textures, &source);

  let slot: Option<u32> = lights.get_projector(key);

  assert!(lights.get_shadowed(key).is_some());
  assert!(slot.is_some());
  assert_eq!(lights.list_texture_slots().collect::<Vec<u32>>(), slot.as_slice());

  // Moved, it samples the same texture.
  lights.set_light(handle, projecting("lights\\lights_lamp"), &mut textures, &source);

  assert_eq!(lights.get_projector(key), slot);

  lights.remove_light(handle);

  assert!(lights.get_shadowed(key).is_none());
  assert_eq!(lights.list_texture_slots().count(), 0);
}

// A light the next frame leaves out is drawn as it was placed.
#[test]
fn states_a_light_for_one_frame() {
  let Some(context) = create_test_context("to hold the lights' textures") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut lights: SceneLights = SceneLights::new();
  let mut handles: ProxyAllocator<RenderPlacedLight> = ProxyAllocator::new();
  let (handle, unplaced) = (handles.allocate(), handles.allocate());
  let key: LightKey = LightKey::Placed(handle);
  let dimmed: RenderLightState = RenderLightState {
    position: Vec3::X,
    color: Vec3::Y,
    range: 4.0,
    share: 0.5,
  };
  lights.set_light(handle, create_point_light(5.0), &mut textures, &source);
  lights.set_states(HashMap::from_iter([(handle, dimmed), (unplaced, dimmed)]));
  assert_eq!(lights.get_state(key), Some(dimmed));
  assert_eq!(lights.list().count(), 1);

  lights.set_states(HashMap::new());
  assert_eq!(lights.get_state(key), None);
}

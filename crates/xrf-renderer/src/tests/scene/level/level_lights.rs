use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_math::Vector3d;
use xrf_renderer_contract::{RenderAssetSource, RenderPlacedLight, RenderTextureGroup};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::lights::light_key::LightKey;
use crate::scene::streaming_pool::StreamingPool;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn spot(projector: &str) -> LightDescription {
  LightDescription {
    kind: LightKind::Spot,
    position: Vector3d::ZERO,
    direction: Vector3d::new(0.0, 0.0, -1.0),
    right: Vector3d::new(1.0, 0.0, 0.0),
    color: [1.0; 3],
    range: 5.0,
    range_jitter: 0.0,
    cone: 1.0,
    near: 0.1,
    projector: Some(Arc::from(projector)),
    animator: None,
    animator_scale: 0.0,
    is_shadowed: true,
    source: LightSource::Lamp,
    volumetric: None,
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
  let mut lights: LevelLights = LevelLights::new();

  assert_eq!(
    lights.list_texture_slots().count(),
    0,
    "nothing is asked for before the lights are read"
  );

  lights.add_lights(
    vec![spot("lights\\lights_lamp"), spot("lights\\lights_wall")],
    &mut textures,
    &source,
  );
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
fn gives_a_placed_light_its_shadow_and_projector_until_it_is_removed() {
  let Some(context) = create_test_context("to ask for a texture on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut lights: LevelLights = LevelLights::new();
  let handle: ProxyHandle<RenderPlacedLight> = ProxyAllocator::new().allocate();
  let key: LightKey = LightKey::Placed(handle);

  lights.set_placed(handle, spot("lights\\lights_lamp"), &mut textures, &source);

  let slot: Option<u32> = lights.get_projector(key);

  assert!(lights.get_shadowed(key).is_some());
  assert!(slot.is_some());
  assert_eq!(lights.list_texture_slots().collect::<Vec<u32>>(), slot.as_slice());

  // Moved, it samples the same texture.
  lights.set_placed(handle, spot("lights\\lights_lamp"), &mut textures, &source);

  assert_eq!(lights.get_projector(key), slot);

  lights.remove_placed(handle);

  assert!(lights.get_shadowed(key).is_none());
  assert_eq!(lights.list_texture_slots().count(), 0);
}

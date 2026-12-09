use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_visual::LightsDescription;

use crate::contract::report::texture::render_texture_group::RenderTextureGroup;
use crate::host::render_asset_source::RenderAssetSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

// The cache frees every slot no scene lists, so one left out would be handed to another texture.
#[test]
fn lists_every_texture_its_lights_and_their_shafts_sample() {
  let Some(context) = create_test_context("to ask for textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut lights: LevelLights = LevelLights::new(&context.device, &ViewBinding::create_layout(&context.device));

  assert_eq!(
    lights.list_texture_slots().count(),
    0,
    "nothing is asked for before the lights are read"
  );

  lights.add_lights(
    LightsDescription {
      projectors: vec![String::from("lights\\lights_lamp")],
      ..LightsDescription::default()
    },
    &mut textures,
    &source,
  );
  textures.retain(&lights.list_texture_slots().collect::<HashSet<u32>>());

  let mut sampled: Vec<String> = textures
    .describe(
      &lights.list_texture_slots().collect::<Vec<u32>>(),
      RenderTextureGroup::Surfaces,
    )
    .into_iter()
    .map(|texture| texture.reference)
    .collect();

  sampled.sort_unstable();
  assert_eq!(
    sampled,
    ["fx\\fx_noise", "lights\\lights_lamp", "lights\\lights_spot01"]
  );
}

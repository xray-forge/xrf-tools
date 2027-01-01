use std::sync::Arc;

use xrf_material::{Material, MaterialNormalMap, StandardMaterial};
use xrf_renderer_contract::RenderAssetSource;
use xrf_renderer_core::FrameEncoder;

use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::static_model_surface_key::StaticModelSurfaceKey;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn create_material(texture: &str) -> Material {
  Material::Standard(StandardMaterial {
    base_color_texture: Some(texture.to_string()),
    ..StandardMaterial::DEFAULT
  })
}

fn ask(material: &Material) -> StaticSurfaceRequest<'_> {
  StaticSurfaceRequest {
    id: 1,
    material,
    hemi: None,
    lightmap: None,
  }
}

#[test]
fn drops_a_model_surface_with_the_last_part_that_uses_it() {
  let Some(context) = create_test_context("to hold model surfaces") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let (crate_side, barrel): (Material, Material) = (create_material("crate"), create_material("barrel"));
  let mut resolve = |surfaces: &mut StaticSurfaces, material: &Material| -> u32 {
    surfaces
      .resolve_model(&ask(material), &mut textures, &source)
      .unwrap()
      .surface
  };

  let row: u32 = resolve(&mut surfaces, &crate_side);

  assert_eq!(resolve(&mut surfaces, &crate_side), row, "a second part shares it");

  let held: Vec<u32> = surfaces.list_texture_slots().collect();

  assert_eq!(held.len(), 1);

  surfaces.release_model(&[StaticModelSurfaceKey::from(&crate_side)]);

  assert_eq!(surfaces.list_texture_slots().collect::<Vec<u32>>(), held);

  surfaces.release_model(&[StaticModelSurfaceKey::from(&crate_side)]);

  assert_eq!(surfaces.list_texture_slots().count(), 0);
  assert_eq!(resolve(&mut surfaces, &barrel), row, "the next surface takes its row");
  assert_ne!(
    resolve(&mut surfaces, &crate_side),
    row,
    "back again, it takes a row of its own"
  );
}

#[test]
fn keeps_apart_the_surfaces_of_two_materials_with_one_base() {
  let Some(context) = create_test_context("to hold model surfaces") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let rows: Vec<u32> = ["planks_normal", "moss_normal"]
    .into_iter()
    .map(|normal_map| {
      let material: Material = Material::Standard(StandardMaterial {
        base_color_texture: Some(String::from("box")),
        normal_map: Some(MaterialNormalMap {
          texture: normal_map.to_owned(),
          companion: String::from("height"),
        }),
        ..StandardMaterial::DEFAULT
      });

      surfaces
        .resolve_model(&ask(&material), &mut textures, &source)
        .unwrap()
        .surface
    })
    .collect();

  assert_ne!(rows[0], rows[1], "each has the normals of its own material");
}

#[test]
fn keeps_a_texture_the_level_samples_when_a_model_lets_go_of_it() {
  let Some(context) = create_test_context("to hold level surfaces") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let shared: Material = create_material("concrete");

  surfaces.resolve_level(&ask(&shared), &mut textures, &source).unwrap();

  let held: Vec<u32> = surfaces.list_texture_slots().collect();

  surfaces.resolve_model(&ask(&shared), &mut textures, &source).unwrap();
  surfaces.release_model(&[StaticModelSurfaceKey::from(&shared)]);

  assert_eq!(surfaces.list_texture_slots().collect::<Vec<u32>>(), held);
}

#[test]
fn writes_a_reused_row_without_growing_the_buffer() {
  let Some(context) = create_test_context("to write surfaces on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let mut encoder: FrameEncoder = FrameEncoder::new(&context.device, FrameEncoder::create_belt(&context.device));
  let size: u64 = surfaces.buffer.get_buffer().size();

  for index in 0..2_000 {
    let material: Material = create_material(&format!("crate_{index}"));

    surfaces.resolve_model(&ask(&material), &mut textures, &source).unwrap();
    surfaces.put(&context.device, &mut encoder);
    surfaces.release_model(&[StaticModelSurfaceKey::from(&material)]);
  }

  assert_eq!(surfaces.buffer.get_buffer().size(), size);
}

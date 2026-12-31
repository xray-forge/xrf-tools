use std::sync::Arc;

use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor};
use xrf_renderer_contract::RenderAssetSource;
use xrf_renderer_core::FrameEncoder;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::static_model_surface_key::StaticModelSurfaceKey;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn create_surface(texture: &str) -> SectorSurface {
  SectorSurface {
    shader_id: 1,
    shader_name: Some(String::from("models\\model")),
    texture_name: Some(texture.to_string()),
    hemi: None,
  }
}

fn ask(surface: &SectorSurface) -> StaticSurfaceRequest<'_> {
  StaticSurfaceRequest {
    surface,
    descriptor: None,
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
  let (crate_side, barrel): (SectorSurface, SectorSurface) = (create_surface("crate"), create_surface("barrel"));
  let mut resolve = |surfaces: &mut StaticSurfaces, surface: &SectorSurface| -> u32 {
    surfaces
      .resolve_model(ask(surface), &mut textures, &source)
      .unwrap()
      .surface
  };

  let row: u32 = resolve(&mut surfaces, &crate_side);

  assert_eq!(resolve(&mut surfaces, &crate_side), row, "a second part shares it");

  let held: Vec<u32> = surfaces.list_texture_slots().collect();

  assert_eq!(held.len(), 1);

  surfaces.release_model(&[StaticModelSurfaceKey::of(&ask(&crate_side))]);

  assert_eq!(surfaces.list_texture_slots().collect::<Vec<u32>>(), held);

  surfaces.release_model(&[StaticModelSurfaceKey::of(&ask(&crate_side))]);

  assert_eq!(surfaces.list_texture_slots().count(), 0);
  assert_eq!(resolve(&mut surfaces, &barrel), row, "the next surface takes its row");
  assert_ne!(
    resolve(&mut surfaces, &crate_side),
    row,
    "back again, it takes a row of its own"
  );
}

#[test]
fn keeps_apart_the_surfaces_of_two_materials_with_one_picture() {
  let Some(context) = create_test_context("to hold model surfaces") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let surface: SectorSurface = create_surface("models\\box.glb#image0");
  let rows: Vec<u32> = ["wood\\planks", "wood\\moss"]
    .into_iter()
    .map(|material| {
      let descriptor: XraySurfaceDescriptor = XraySurfaceDescriptor::opaque(None, XraySurfaceDeclaration::Undeclared)
        .resolved_from("models\\model", &[material.to_owned()]);

      surfaces
        .resolve_model(
          StaticSurfaceRequest {
            surface: &surface,
            descriptor: Some(&descriptor),
          },
          &mut textures,
          &source,
        )
        .unwrap()
        .surface
    })
    .collect();

  assert_ne!(rows[0], rows[1], "each has the bump of its own material");
}

#[test]
fn keeps_a_texture_the_level_samples_when_a_model_lets_go_of_it() {
  let Some(context) = create_test_context("to hold level surfaces") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let shared: SectorSurface = create_surface("concrete");

  surfaces.resolve_level(ask(&shared), &mut textures, &source).unwrap();

  let held: Vec<u32> = surfaces.list_texture_slots().collect();

  surfaces.resolve_model(ask(&shared), &mut textures, &source).unwrap();
  surfaces.release_model(&[StaticModelSurfaceKey::of(&ask(&shared))]);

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
    let surface: SectorSurface = create_surface(&format!("crate_{index}"));

    surfaces.resolve_model(ask(&surface), &mut textures, &source).unwrap();
    surfaces.put(&context.device, &mut encoder);
    surfaces.release_model(&[StaticModelSurfaceKey::of(&ask(&surface))]);
  }

  assert_eq!(surfaces.buffer.get_buffer().size(), size);
}

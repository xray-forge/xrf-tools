use std::sync::Arc;

use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::SectorSurface;

use crate::contract::overlay::render_selection_target::RenderSelectionTarget;
use crate::frame::frame_encoder::FrameEncoder;
use crate::host::level::spawn::model::static_model_mobility::StaticModelMobility;
use crate::host::level::spawn::model::static_model_place::StaticModelPlace;
use crate::host::render_asset_source::RenderAssetSource;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::item::model::static_model::StaticModel;
use crate::scene::static_scene::item::model::static_model_part::StaticModelPart;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

/// One triangle a part, each part of its own shader.
fn create_model(parts: usize) -> StaticModel {
  StaticModel {
    words: vec![0; StaticLayout::STRIDE as usize * 3],
    indices: vec![0, 1, 2],
    parts: (0..parts)
      .map(|index| StaticModelPart {
        indices: (0, 3),
        clusters: vec![(0, 1, Vec4::new(0.0, 0.0, 0.0, 1.0))],
        surface: SectorSurface {
          shader_id: 0,
          shader_name: Some(format!("models/part_{index}")),
          texture_name: Some(String::from("test")),
          hemi: None,
        },
        descriptor: None,
      })
      .collect(),
    sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
    bounds: [Vec3::splat(-1.0), Vec3::ONE],
    skin: None,
  }
}

fn place(object: u32) -> StaticModelPlace {
  StaticModelPlace {
    object,
    transform: Mat4::from_translation(Vec3::new(object as f32 * 10.0, 0.0, 0.0)),
    lighting: None,
    group: 0,
    mobility: StaticModelMobility::Static,
  }
}

#[test]
fn stands_objects_as_a_model_and_takes_them_out_again() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let (mut models, mut objects): (ProxyAllocator<StaticModelProxy>, ProxyAllocator<StaticObjectProxy>) =
    (ProxyAllocator::new(), ProxyAllocator::new());
  let model: ProxyHandle<StaticModelProxy> = models.allocate();

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(2),
    )
    .unwrap();

  let standing: Vec<ProxyHandle<StaticObjectProxy>> = (1..=3)
    .map(|object| {
      let handle: ProxyHandle<StaticObjectProxy> = objects.allocate();

      scene.add_object(device, queue, handle, model, &place(object)).unwrap();

      handle
    })
    .collect();

  scene.prepare_draws(device, queue, &mut encoder);

  assert_eq!(scene.geometry.get_row_count(), 6, "a row an object and part");
  assert_eq!(scene.cull.get_list_capacity(), 6);
  assert_eq!(scene.get_object_sphere(2), Some(Vec4::new(20.0, 0.0, 0.0, 1.0)));

  let at: u32 = scene
    .resolve_selection(&RenderSelectionTarget::Spawn { object: 2 })
    .and_then(|selection| selection.place)
    .unwrap();

  assert_eq!(scene.resolve_spawn_pick(at), Some(2));
  assert!(scene.remove_object(standing[1]));
  assert!(!scene.remove_object(standing[1]), "it is gone already");

  scene.prepare_draws(device, queue, &mut encoder);

  assert_eq!(scene.geometry.get_row_count(), 4);
  assert_eq!(scene.cull.get_list_capacity(), 4);
  assert_eq!(scene.resolve_spawn_pick(at), None);
  assert!(!scene.has_object(2) && scene.has_object(1) && scene.has_object(3));

  scene
    .add_object(device, queue, objects.allocate(), model, &place(2))
    .unwrap();

  assert!(scene.has_object(2), "shown again, it stands again");
  assert!(scene.remove_model(model));

  scene.prepare_draws(device, queue, &mut encoder);
  queue.submit([encoder.finish().0]);

  assert_eq!(scene.geometry.get_row_count(), 0);
  assert_eq!(scene.cull.get_list_capacity(), 0);
  assert!(
    !(1..=3).any(|object| scene.has_object(object)),
    "its objects went with it"
  );
  assert_eq!(scene.get_pools().clusters.used, 0, "its clusters were given back");
  assert_eq!(scene.get_pools().places.used, 1, "only the origin place is held");
  assert!(
    scene
      .add_object(device, queue, objects.allocate(), model, &place(4))
      .is_err()
  );
}

/// A blended model surface's descriptor, strictly sorted or not, as `models\window` and its kin describe one.
fn blended(is_strict_sorting: bool) -> XraySurfaceDescriptor {
  XraySurfaceDescriptor {
    draw: XraySurfaceDraw::Blended { reference: 0 },
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Described {
        class: String::from("MODELEbB"),
        is_alpha_used: Some(true),
        alpha_reference: None,
        is_strict_sorting,
      },
    )
  }
}

// A model's translucent parts are drawn only from the sorted list each of its objects carries, so a strictly sorted
// part left off it would stand in the scene and never be drawn.
#[test]
fn lists_every_translucent_part_of_a_model_to_be_drawn_sorted() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let (mut models, mut objects): (ProxyAllocator<StaticModelProxy>, ProxyAllocator<StaticObjectProxy>) =
    (ProxyAllocator::new(), ProxyAllocator::new());
  let model: ProxyHandle<StaticModelProxy> = models.allocate();
  let mut parts: StaticModel = create_model(3);

  parts.parts[1].descriptor = Some(blended(false));
  parts.parts[2].descriptor = Some(blended(true));

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &parts,
    )
    .unwrap();
  scene
    .add_object(device, queue, objects.allocate(), model, &place(1))
    .unwrap();

  let sorted: Vec<usize> = scene.list_sorted_places().map(|place| place.clusters.len()).collect();

  assert_eq!(sorted, [2], "one object, its blended and its strictly sorted part");
}

#[test]
fn tells_a_cache_only_of_changes_within_what_it_covers() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device, queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let (mut models, mut objects): (ProxyAllocator<StaticModelProxy>, ProxyAllocator<StaticObjectProxy>) =
    (ProxyAllocator::new(), ProxyAllocator::new());
  let model: ProxyHandle<StaticModelProxy> = models.allocate();

  scene
    .add_model(
      &mut StaticItemContext {
        device,
        queue,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      model,
      &create_model(1),
    )
    .unwrap();

  // A model alone stands nowhere: no cache is told of it.
  let before: usize = scene.get_contents();
  let near = |sphere: Vec4| sphere.truncate().distance(Vec3::new(20.0, 0.0, 0.0)) < sphere.w + 5.0;
  let far = |sphere: Vec4| sphere.truncate().distance(Vec3::new(500.0, 0.0, 0.0)) < sphere.w + 5.0;

  assert!(!scene.is_changed_since(before - 1, near));

  // An object stood at 20 m along x is within the near volume and not the far one.
  let handle: ProxyHandle<StaticObjectProxy> = objects.allocate();

  scene.add_object(device, queue, handle, model, &place(2)).unwrap();

  assert!(scene.is_changed_since(before, near));
  assert!(!scene.is_changed_since(before, far));
  assert!(!scene.is_changed_since(scene.get_contents(), near));

  // Taken out again, it changes the near volume once more.
  let stood: usize = scene.get_contents();

  scene.remove_object(handle);

  assert!(scene.is_changed_since(stood, near));
  assert!(!scene.is_changed_since(stood, far));
}

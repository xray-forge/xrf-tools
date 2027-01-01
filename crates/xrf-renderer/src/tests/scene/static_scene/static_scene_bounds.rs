//! Boxes the level stands in, which the sun's maps reach over: its sectors', or the one around its objects.

use std::sync::Arc;

use xrf_math::glam::Vec3;
use xrf_math::{Aabb, Vector3d};
use xrf_renderer_contract::{
  RenderAssetSource, RenderModel, RenderSector, StaticModelMobility, StaticModelPlace, StaticObjectTransform,
  StaticSector,
};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, ProxyHandle, UploadContext};

use crate::lighting::sun::static_depth_range::StaticDepthRange;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::scene::static_scene::static_scene_transforms::{Scene, at, stand};
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_sectors::add_sector;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

/// Returns the box around objects a metre in radius that stand along `x` from `first` to `last`.
fn around(first: f32, last: f32) -> Aabb {
  Aabb {
    min: Vector3d::new(first - 1.0, -1.0, -1.0),
    max: Vector3d::new(last + 1.0, 1.0, 1.0),
  }
}

#[test]
fn a_scene_without_sectors_is_bounded_by_its_objects_where_they_stand_now() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene {
    mut scene,
    static_object,
    movable,
  } = stand(device, queue, &mut encoder);

  let model: ProxyHandle<RenderModel> = scene.list_movable().next().unwrap().1.model;

  assert_eq!(scene.list_level_bounds(), [around(10.0, 20.0)]);

  scene.update_transforms(&[StaticObjectTransform {
    handle: movable,
    transform: at(40.0),
    is_teleport: false,
  }]);

  assert_eq!(scene.list_level_bounds(), [around(10.0, 40.0)], "a moved object");

  scene.remove_object(movable);
  scene
    .add_object(
      device,
      &mut encoder,
      movable,
      model,
      &StaticModelPlace {
        object: 2,
        transform: at(90.0),
        lighting: None,
        group: 0,
        mobility: StaticModelMobility::FirstPerson,
      },
    )
    .unwrap();

  assert_eq!(
    scene.list_level_bounds(),
    [around(10.0, 10.0)],
    "a first-person object stands in the eye's space"
  );

  scene.remove_object(static_object);

  assert!(scene.list_level_bounds().is_empty(), "nothing stands in the level");

  queue.submit([encoder.finish().0]);
}

#[test]
fn a_level_is_bounded_by_its_sectors_whatever_stands_past_them() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let Scene { mut scene, .. } = stand(device, queue, &mut encoder);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();

  add_sector(
    &mut scene,
    &mut StaticItemContext {
      device,
      encoder: &mut encoder,
      textures: &mut textures,
      source: &source,
    },
    &[],
    sectors.allocate(),
    StaticStagedSector::stage(&UploadContext::new(device), StaticSector::from(create_sector(0)), &[])
      .unwrap()
      .records,
  )
  .unwrap();

  // The sector ends 11 metres along, and the farther object 21.
  let range: StaticDepthRange = StaticDepthRange::from_boxes(&scene.list_level_bounds(), Vec3::X);

  assert!((range.farthest - 11.0).abs() < 1e-5, "{range:?}");

  queue.submit([encoder.finish().0]);
}

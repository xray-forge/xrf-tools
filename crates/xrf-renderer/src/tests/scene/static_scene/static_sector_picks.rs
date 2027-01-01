use std::sync::Arc;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderAssetSource, RenderSector, RenderSelectionTarget, StaticSector};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, ProxyHandle, UploadContext};

use crate::lighting::sun::static_depth_range::StaticDepthRange;
use crate::scene::static_scene::draw::static_pick::StaticPick;
use crate::scene::static_scene::item::sector::static_placed_sector::StaticPlacedSector;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_sectors::add_sector;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn select(scene: &StaticScene, sector: u32) -> Vec<u32> {
  scene
    .resolve_selection(&RenderSelectionTarget::Surface {
      sector,
      shader_id: 0,
      mesh: None,
      place: None,
    })
    .map(|selection| selection.runs.iter().flat_map(|[first, end]| *first..*end).collect())
    .unwrap_or_default()
}

// A second sector follows the first in every buffer, and each cluster its selection marks picks back to it.
#[test]
fn picks_each_sector_through_where_it_was_put() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  for sector in [7, 9] {
    let handle: ProxyHandle<RenderSector> = sectors.allocate();

    add_sector(
      &mut scene,
      &mut StaticItemContext {
        device,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      &[],
      handle,
      StaticStagedSector::stage(
        &UploadContext::new(device),
        StaticSector::from(create_sector(sector)),
        &[],
      )
      .unwrap()
      .records,
    )
    .unwrap();
  }

  queue.submit([encoder.finish().0]);

  // By what the sectors draw, though the sphere about it is over ten metres across: from the ground to the triangle
  // five metres over it, across to the triangle's far edge, and from corner to corner aslant.
  for (direction, nearest, farthest) in [
    (Vec3::Y, 0.0, 5.0),
    (Vec3::X, -1.0, 11.0),
    (Vec3::NEG_X, -11.0, 1.0),
    (Vec3::new(0.6, 0.8, 0.0), -0.6, 10.6),
  ] {
    let range: StaticDepthRange = StaticDepthRange::from_boxes(&scene.list_level_bounds(), direction);

    assert!(
      (range.nearest - nearest).abs() < 1e-5 && (range.farthest - farthest).abs() < 1e-5,
      "{range:?} along {direction}"
    );
  }

  let (first, second): (Vec<u32>, Vec<u32>) = (select(&scene, 7), select(&scene, 9));

  assert!(!first.is_empty() && !second.is_empty(), "{first:?} {second:?}");
  assert!(
    first.iter().max() < second.iter().min(),
    "the second sector's clusters stand past the first's: {first:?} {second:?}"
  );
  assert_eq!(scene.get_pools().clusters.used as usize, first.len() + second.len());

  for (sector, clusters) in [(7, &first), (9, &second)] {
    for cluster in clusters {
      let picked: Option<StaticPick> = scene.resolve_pick(*cluster, 0);

      assert_eq!(
        picked.map(|StaticPick { info, instance }| (info.sector, info.shader_id, instance)),
        Some((sector, 0, None)),
        "cluster {cluster}"
      );
    }
  }

  assert!(select(&scene, 8).is_empty(), "no sector 8 was put");
  assert!(scene.resolve_pick(second.iter().max().unwrap() + 1, 0).is_none());
}

#[test]
fn frees_the_ranges_of_a_sector_it_does_not_add() {
  let Some(context) = create_test_context("to hold a scene") else {
    return;
  };
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let uploads: UploadContext = UploadContext::new(device);
  let mut textures: TextureCache = TextureCache::new(device, queue, &create_workers());
  let mut scene: StaticScene = StaticScene::new(device);
  let mut sectors: ProxyAllocator<RenderSector> = ProxyAllocator::new();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
  let mut context: StaticItemContext<'_> = StaticItemContext {
    device,
    encoder: &mut encoder,
    textures: &mut textures,
    source: &source,
  };
  let handle: ProxyHandle<RenderSector> = sectors.allocate();
  let mut place = |scene: &mut StaticScene, sector: u32| -> StaticPlacedSector {
    let staged: StaticStagedSector =
      StaticStagedSector::stage(&uploads, StaticSector::from(create_sector(sector)), &[]).unwrap();

    scene.place_sector(&mut context, &[], staged.records).unwrap()
  };

  // Both are placed before either is added, as two posted in one frame are.
  let (mut first, mut second): (StaticPlacedSector, StaticPlacedSector) = (place(&mut scene, 7), place(&mut scene, 9));
  let (first_staged, second_staged) = (first.stage(&uploads), second.stage(&uploads));

  scene.add_sector(&encoder, handle, first, first_staged).unwrap();

  let used: u32 = select(&scene, 7).len() as u32;

  assert!(
    scene.add_sector(&encoder, handle, second, second_staged).is_err(),
    "the handle is taken"
  );
  assert_eq!(scene.get_pools().clusters.used, used);

  queue.submit([encoder.finish().0]);
}

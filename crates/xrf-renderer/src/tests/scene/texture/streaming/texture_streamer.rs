use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_material::{Material, StandardMaterial};
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrame, RenderAssetSource, RenderSceneId, RenderSector, RenderTextureQuality, StaticSector,
};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, UploadContext};
use xrf_streaming::LoadWorkers;

use crate::context::gpu_context::GpuContext;
use crate::scene::static_scene::item::sector::static_sector_records::StaticSectorRecords;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::texture::streaming::streamed_texture::StreamedTexture;
use crate::scene::texture::streaming::texture_streamer::TextureStreamer;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;
use crate::scene::texture::streaming::texture_streaming_request::TextureStreamingRequest;
use crate::scene::texture::streaming::texture_streaming_view::TextureStreamingView;
use crate::scene::texture::texture_cache::TextureCache;
use crate::tests::scene::static_scene::sector_fixture::create_sector;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_sectors::add_sector;
use crate::tests::support::test_source::DetailedSource;
use crate::tests::support::test_textures::update_textures;
use crate::tests::support::test_workers::create_workers;

/// Longer than any load should take, even with several suites on the machine.
const WAIT: Duration = Duration::from_secs(30);

/// Level of one sector at the origin, whose texture repeats once a metre, with its streamer.
struct Level<'a> {
  context: &'a GpuContext,
  workers: LoadWorkers,
  textures: TextureCache,
  statics: StaticScene,
  streamer: TextureStreamer,
}

impl<'a> Level<'a> {
  fn open(context: &'a GpuContext) -> Self {
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&context.device, &context.queue);
    let source: Arc<dyn RenderAssetSource> = Arc::new(DetailedSource { quality: None });
    let workers: LoadWorkers = create_workers();
    let mut textures: TextureCache = TextureCache::new(device, queue, &workers);
    let mut statics: StaticScene = StaticScene::new(device);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));
    let materials: [Material; 1] = [Material::Standard(StandardMaterial {
      base_color_texture: Some(String::from("test")),
      ..StandardMaterial::DEFAULT
    })];
    let mut records: StaticSectorRecords = StaticStagedSector::stage(
      &UploadContext::new(device),
      StaticSector::from(create_sector(0)),
      &materials,
    )
    .unwrap()
    .records;

    records.streaming_bounds.push(TextureStreamingBounds {
      sphere: Vec4::new(0.0, 0.0, 0.0, 1.0),
      uv_density: Vec2::ONE,
      surface: 1,
    });
    textures.set_quality(RenderTextureQuality::Full, true);
    add_sector(
      &mut statics,
      &mut StaticItemContext {
        device,
        encoder: &mut encoder,
        textures: &mut textures,
        source: &source,
      },
      &materials,
      ProxyAllocator::<RenderSector>::new().allocate(),
      records,
    )
    .unwrap();
    queue.submit([encoder.finish().0]);

    Self {
      context,
      workers,
      textures,
      statics,
      streamer: TextureStreamer::default(),
    }
  }

  /// Streams for a view `distance` metres away until it has its mips, and returns the size resident then.
  fn show_from(&mut self, distance: f32) -> u32 {
    let view: TextureStreamingView = TextureStreamingView::new(
      &CameraFrame {
        position: Vec3::X * distance,
        ..CameraFrame::default()
      }
      .to_view(1.0, f32::INFINITY),
      1000,
      0.0,
    );
    let started: Instant = Instant::now();

    loop {
      update_textures(&mut self.textures, self.context);
      self.streamer.update(
        &mut self.textures,
        &self.workers,
        vec![TextureStreamingRequest {
          scene: RenderSceneId(1),
          statics: &self.statics,
          views: vec![view],
        }],
      );

      if self.streamer.is_settled(&self.textures)
        && let Some(texture) = self.textures.list_streamed().next()
      {
        let StreamedTexture { chain, mip, .. } = texture;

        assert_eq!(chain.first_mip, mip, "what was chosen is resident");

        return chain.get_size(mip);
      }

      assert!(started.elapsed() < WAIT, "the texture settles");
      std::thread::sleep(Duration::from_millis(5));
    }
  }
}

#[test]
fn a_texture_is_as_sharp_as_the_view_needs() {
  let Some(context) = create_test_context("to stream to") else {
    return;
  };
  let mut level: Level<'_> = Level::open(&context);

  assert_eq!(level.show_from(5000.0), TextureCache::MIN_STREAMED_SIZE, "far");
  assert_eq!(level.show_from(3.0), 1024, "near");
  assert_eq!(level.show_from(5000.0), TextureCache::MIN_STREAMED_SIZE, "far again");
}

// Two of a thousand texels fall in a pixel 1.7 m away, past the load margin of five metres and the sphere's one.
#[test]
fn a_mip_stays_between_the_margins_whichever_way_the_view_came() {
  let Some(context) = create_test_context("to stream to") else {
    return;
  };
  let mut level: Level<'_> = Level::open(&context);
  let between: f32 = 9.5;

  assert_eq!(level.show_from(5000.0), 512);
  assert_eq!(level.show_from(between), 512, "coming, not needed yet");
  assert_eq!(level.show_from(3.0), 1024);
  assert_eq!(level.show_from(between), 1024, "leaving, still kept");
}

// A budget that shrinks while the view keeps moving must still be met.
#[test]
fn a_budget_waits_for_changing_mips_but_not_for_ever() {
  let Some(context) = create_test_context("to stream to") else {
    return;
  };
  let mut level: Level<'_> = Level::open(&context);

  assert_eq!(level.show_from(5000.0), 512);

  let slot: u32 = level.textures.list_streamed().next().unwrap().slot;

  level.textures.stream(slot, 1024);
  assert!(!level.textures.has_settled_mips());
  level.streamer.update_budget(1, &level.textures);
  assert_eq!(
    level.show_from(3.0),
    1024,
    "the budget measured meanwhile is passed over"
  );

  level.textures.stream(slot, 512);

  for _ in 0..3 {
    level.streamer.update_budget(1, &level.textures);
  }

  assert_eq!(level.show_from(3.0), 512, "one of several in a row is not");
}

#[test]
fn a_texture_past_the_budget_gives_up_its_largest_mips_and_gets_them_back() {
  let Some(context) = create_test_context("to stream to") else {
    return;
  };
  let mut level: Level<'_> = Level::open(&context);

  assert_eq!(level.show_from(3.0), 1024);

  let slot: u32 = level.textures.list_streamed().next().unwrap().slot;

  level.streamer.set_budget(1);
  assert_eq!(level.show_from(3.0), TextureCache::MIN_STREAMED_SIZE);

  // First reads on their way are not counted yet, so they need room of their own.
  level.streamer.set_budget(LoadWorkers::STAGING_BUDGET);
  assert_eq!(level.show_from(3.0), 1024);
  assert!(level.textures.find_footprint(slot).is_none());

  level.streamer.set_budget(u64::MAX);
  assert_eq!(level.show_from(3.0), 1024);
  assert!(level.textures.find_footprint(slot).is_some());
}

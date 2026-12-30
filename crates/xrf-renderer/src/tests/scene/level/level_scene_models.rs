use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderLevelSource, RenderModel, RenderSceneFrame, RenderSceneUpdate, RenderStreamingProgress,
};
use xrf_renderer_core::{FrameEncoder, ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;

use crate::context::gpu_context::GpuContext;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_models::create_model;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_textures::update_textures;
use crate::tests::support::test_workers::create_workers;

struct TestLevel {
  context: GpuContext,
  source: Arc<dyn RenderLevelSource>,
  workers: LoadWorkers,
  textures: TextureCache,
  weather_textures: WeatherTextureCache,
  opened: Instant,
  scene: LevelScene,
}

impl TestLevel {
  fn new(context: GpuContext) -> Self {
    let source: Arc<dyn RenderLevelSource> = Arc::new(EmptySource);
    let workers: LoadWorkers = create_workers();
    let textures: TextureCache = TextureCache::new(&context.device, &context.queue, &workers);
    let opened: Instant = Instant::now();

    Self {
      weather_textures: WeatherTextureCache::new(&context.queue, &workers, textures.get_uploads()),
      scene: LevelScene::new(&context.device, Arc::clone(&source), workers.clone(), opened),
      context,
      source,
      workers,
      textures,
      opened,
    }
  }

  /// Applies `updates` in one frame and returns the models it reports as settled.
  fn advance(&mut self, updates: Vec<RenderSceneUpdate>) -> Vec<ProxyHandle<RenderModel>> {
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&self.context.device, &self.context.queue);
    let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

    self.scene.advance(
      FrameUpload {
        device,
        queue,
        encoder: &mut encoder,
      },
      &mut self.textures,
      &mut self.weather_textures,
      &mut TimeSliceScheduler::new(),
      RenderSceneFrame {
        source: Arc::clone(&self.source),
        workers: self.workers.clone(),
        opened: self.opened,
        level_time: Duration::ZERO,
        engine_time: Duration::ZERO,
        driver: None,
        is_released: false,
        updates,
        streaming: RenderStreamingProgress {
          done: LevelPart::LOADED.into_iter().fold(LevelParts::NONE, LevelParts::with),
          ..RenderStreamingProgress::default()
        },
        skeleton_segments: Arc::default(),
        gust: Default::default(),
        campfire_shares: HashMap::default(),
        slow_zones: Default::default(),
        is_detector_hidden_lit: false,
        motions: HashMap::default(),
        camera_hemi: None,
        sounding: Vec::new(),
        grass_benders: Vec::new(),
        is_covered: false,
      },
    );

    self.scene.take_feedback().settled_models
  }
}

// The world draws no object of a model that is never reported.
#[test]
fn reports_each_model_once_as_its_textures_settle_and_none_removed_before() {
  let Some(context) = create_test_context("to load textures on") else {
    return;
  };
  let mut level: TestLevel = TestLevel::new(context);
  let mut models: ProxyAllocator<RenderModel> = ProxyAllocator::new();
  let (kept, removed): (ProxyHandle<RenderModel>, ProxyHandle<RenderModel>) = (models.allocate(), models.allocate());
  let add = |handle: ProxyHandle<RenderModel>| RenderSceneUpdate::AddModel {
    handle,
    model: create_model(1),
  };
  let mut settled: Vec<ProxyHandle<RenderModel>> =
    level.advance(vec![add(kept), add(removed), RenderSceneUpdate::RemoveModel(removed)]);

  assert!(settled.is_empty(), "its textures still load");

  let started: Instant = Instant::now();

  while settled.is_empty() {
    assert!(
      started.elapsed() < Duration::from_secs(10),
      "the textures never settled"
    );
    std::thread::sleep(Duration::from_millis(2));
    update_textures(&mut level.textures, &level.context);
    settled = level.advance(Vec::new());
  }

  assert_eq!(settled, [kept]);
  assert!(level.advance(Vec::new()).is_empty(), "it is reported once");
}

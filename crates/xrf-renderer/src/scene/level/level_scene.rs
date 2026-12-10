use std::collections::{BTreeSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::SectorPackage;

use crate::camera::camera_view::CameraView;
use crate::contract::report::load::render_load_report::RenderLoadReport;
use crate::contract::report::texture::render_texture_group::RenderTextureGroup;
use crate::contract::report::texture::render_texture_report::RenderTextureReport;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::scene::ai_map::ai_map_level::AiMapLevel;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::host::level::render_level_source::RenderLevelSource;
use crate::host::render_asset_source::RenderAssetSource;
use crate::host::world::feedback::render_model_failure::RenderModelFailure;
use crate::host::world::feedback::render_scene_feedback::RenderSceneFeedback;
use crate::host::world::feedback::render_sector_failure::RenderSectorFailure;
use crate::host::world::render_grass_bender::RenderGrassBender;
use crate::host::world::render_scene_frame::RenderSceneFrame;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::lighting::wind::ambient_gust::AmbientGust;
use crate::scene::level::level_clock::LevelClock;
use crate::scene::level::level_grass::LevelGrass;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::load::level_load::LevelLoad;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::particles::level_particles::LevelParticles;
use crate::scene::level::scene_asks::SceneAsks;
use crate::scene::level::wetness::level_wetness::LevelWetness;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_sector_proxy::StaticSectorProxy;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::scene::texture::weather_texture_kind::WeatherTextureKind;

mod level_scene_sectors;
mod level_scene_updates;

/// A level as the renderer holds it, whatever views draw it: its static geometry, grass, lights and the effects and
/// motions living in it, and the models its weather draws. The world streams it in and owns the files and their
/// failures; the scene owns what is resident on the GPU, reports how far that is ready, and tells the world what it
/// could not take in.
pub(crate) struct LevelScene {
  pub source: Arc<dyn RenderLevelSource>,
  pub grass: LevelGrass,
  /// The level's AI map for the debug views; none until posted or for a level without one.
  pub ai_map: Option<AiMapLevel>,
  pub statics: StaticScene,
  /// The static geometry's acceleration structures, while a view of it traces rays on a device that can: tracing is
  /// opted into, and the structures take some 150 MB on Zaton.
  pub trace: Option<StaticTrace>,
  /// The cubes the scene's environment-mapped models mix toward, by environment slot from the second, as of the cache's
  /// generation of them.
  pub environments: (u64, Vec<String>),
  clock: LevelClock,
  pub lights: LevelLights,
  /// The shadow faces the lights cast, which every view of it shares.
  pub light_shadows: LevelLightShadows,
  pub particles: LevelParticles,
  /// Milliseconds the last sector taken in took to put into the scene.
  sector_time: f32,
  /// What its load reports, from how far the world streamed it.
  load: LevelLoad,
  /// Every texture slot it samples, each once, as the last frame left them.
  texture_slots: Vec<u32>,
  /// The viewport driving what it simulates by its camera, as the world named it.
  driver: Option<RenderViewportId>,
  /// Every skinned object's bones as segments, which the skeleton overlay draws.
  pub skeleton_segments: Arc<[(Vec3, Vec3)]>,
  /// The level objects' helper wires, and the ids of those whose objects sound, ascending, which draw lit.
  pub helpers: LevelHelpers,
  pub sounding: Vec<u32>,
  /// The wind the ambient effects blow, how much of each campfire's idle light shows, and which zones run slow.
  pub gust: AmbientGust,
  pub campfire_shares: HashMap<u16, f32>,
  pub slow_zones: HashSet<u16>,
  /// Whether the lights of the artefacts a detector must reveal are lit.
  pub is_detector_hidden_lit: bool,
  /// The driving camera's smoothed hemi, none where it is not estimated.
  pub camera_hemi: Option<f32>,
  /// What bends the grass besides each view's camera.
  pub grass_benders: Vec<RenderGrassBender>,
  /// How wet the level is and how full its puddles, which every view of it wets its surfaces by.
  pub(super) wetness: LevelWetness,
  /// The engine's time at this frame (`RenderSceneFrame::engine_time`), which the particles step and start by.
  engine_time: Duration,
  /// The sectors and the spawned models it could not take in since the world was last told.
  sector_failures: Vec<RenderSectorFailure>,
  model_failures: Vec<RenderModelFailure>,
  /// The sectors the world posted that wait to be taken in, in the order posted, and the frames the first has waited.
  pending: VecDeque<(ProxyHandle<StaticSectorProxy>, SectorPackage)>,
  waited: u32,
}

impl LevelScene {
  /// Makes the scene of `source` on its first frame, its clock begun at `opened` (`RenderSceneFrame::opened`).
  pub(crate) fn new(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view_layout: &wgpu::BindGroupLayout,
    source: Arc<dyn RenderLevelSource>,
    opened: Instant,
  ) -> Self {
    // Taken first, so the load is timed from the start of making the scene.
    let made: Instant = Instant::now();
    let statics: StaticScene = StaticScene::new(device, queue);

    Self {
      grass: LevelGrass::default(),
      ai_map: None,
      lights: LevelLights::new(),
      light_shadows: LevelLightShadows::new(device, view_layout),
      particles: LevelParticles::new(device),
      statics,
      trace: None,
      environments: (0, Vec::new()),
      clock: LevelClock::new(opened),
      sector_time: 0.0,
      load: LevelLoad::new(made),
      texture_slots: Vec::new(),
      driver: None,
      skeleton_segments: Arc::from([]),
      helpers: LevelHelpers::default(),
      sounding: Vec::new(),
      gust: AmbientGust::default(),
      campfire_shares: HashMap::new(),
      slow_zones: HashSet::new(),
      is_detector_hidden_lit: true,
      camera_hemi: None,
      grass_benders: Vec::new(),
      wetness: LevelWetness::default(),
      engine_time: Duration::ZERO,
      sector_failures: Vec::new(),
      model_failures: Vec::new(),
      pending: VecDeque::new(),
      waited: 0,
      source,
    }
  }

  /// Takes a frame the world gave it: applies what it posted, the sectors as `scheduler` grants them, keeps what its
  /// effects and motions do, moves the lights its motions carry, readies the static draws, and asks for the cubes its
  /// surfaces mix toward; the sectors it could not take in are told back with its feedback. Its acceleration
  /// structures follow (`update_trace`, `drop_trace`).
  pub(crate) fn advance(
    &mut self,
    FrameUpload { device, queue, encoder }: FrameUpload<'_>,
    textures: &mut TextureCache,
    weather_textures: &mut WeatherTextureCache,
    scheduler: &mut TimeSliceScheduler,
    frame: RenderSceneFrame,
  ) {
    let RenderSceneFrame {
      source,
      // The level's clock begins once, in `LevelScene::new`.
      opened: _,
      level_time,
      engine_time,
      driver,
      updates,
      streaming,
      skeleton_segments,
      gust,
      campfire_shares,
      slow_zones,
      is_detector_hidden_lit,
      motions,
      camera_hemi,
      sounding,
      grass_benders,
    } = frame;

    // The world moves a scene onto a next source of its level, which every read from now on goes through.
    self.source = source;
    // Set before the updates, which start effects at this time.
    self.engine_time = engine_time;
    self.clock.set_played(level_time);

    let assets: Arc<dyn RenderAssetSource> = Arc::clone(&self.source) as Arc<dyn RenderAssetSource>;

    if self.environments.0 != textures.get_environments().get_generation() {
      self.environments = (
        textures.get_environments().get_generation(),
        textures.get_environments().list().to_vec(),
      );
    }

    // Only the cubes this scene samples are kept loaded; another scene's are bound as placeholders here.
    for slot in &self.statics.surfaces.environment_slots {
      if let Some(reference) = textures.get_environments().get(*slot) {
        weather_textures.request(reference, WeatherTextureKind::Cube, &assets);
      }
    }

    let mut context: StaticItemContext<'_> = StaticItemContext {
      device,
      queue,
      encoder: &mut *encoder,
      textures: &mut *textures,
      source: &assets,
    };

    self.apply(&mut context, updates);
    self.add_sectors(&mut context, scheduler);

    // Refilled in place, so a frame allocates nothing once the list is as long as it gets.
    let mut slots: Vec<u32> = std::mem::take(&mut self.texture_slots);

    slots.clear();
    slots.extend(self.list_texture_slots());
    slots.sort_unstable();
    slots.dedup();
    self.texture_slots = slots;

    let waiting: (u32, u64) = self.pending.iter().fold((0, 0), |(sectors, bytes), (_, package)| {
      (sectors + 1, bytes + package.buffer.len() as u64)
    });

    self.load.advance(streaming, waiting, &self.texture_slots, textures);
    self.driver = driver;
    self.skeleton_segments = skeleton_segments;
    self.gust = gust;
    self.campfire_shares = campfire_shares;
    self.slow_zones = slow_zones;
    self.is_detector_hidden_lit = is_detector_hidden_lit;
    self.camera_hemi = camera_hemi;
    self.sounding = sounding;
    self.grass_benders = grass_benders;
    self.lights.begin_frame(&motions);
    self.helpers.follow(&motions);
    self.statics.prepare_draws(device, queue, encoder);
  }

  /// The viewport driving what it simulates by its camera, as the world named it; none while no viewport shows it.
  pub(crate) fn get_driver(&self) -> Option<RenderViewportId> {
    self.driver
  }

  /// Milliseconds the last sector taken in took to put into the scene.
  pub(crate) fn get_sector_time(&self) -> f32 {
    self.sector_time
  }

  /// Begins this frame's step by the actor's view, once before any view prepares.
  ///
  /// Starts the particle step on the frame's `pool`, joined in [`Self::settle`], and advances the wetness by that view's
  /// rain.
  pub(crate) fn begin_frame(
    &mut self,
    actor: &CameraView,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
    pool: &ThreadPool,
  ) {
    let time: LevelTime = self.get_time();

    self.particles.start_simulation(actor, options, self.engine_time, pool);
    self.wetness.advance(lighting, &options.features.rain, time);
  }

  /// Settles what its views asked of it this frame, its driving view's first, once every one has readied its frame and
  /// before any finishes it: the lights' faces every view wants, and the effects' step, which each view then fills its
  /// quads from.
  pub(crate) fn settle<'a>(&mut self, views: impl IntoIterator<Item = &'a SceneAsks>) {
    let lights: Vec<&LightAsks> = views.into_iter().map(|asks| &asks.lights).collect();

    self.light_shadows.settle(&lights, &self.lights, &self.statics);
    self.particles.settle();
  }

  /// Offers `scheduler` the lights' faces its views' asks left wanting a draw this frame.
  pub(crate) fn offer_shadows(&mut self, scheduler: &mut TimeSliceScheduler) {
    self.light_shadows.offer(scheduler);
  }

  /// Forgets the lights' faces this frame drew, where its frame was not submitted.
  pub(crate) fn abandon_shadows(&mut self) {
    self.light_shadows.abandon_frame();
  }

  /// Makes its acceleration structures where a view of it traces rays and its static scene is traced, and brings them
  /// up to this frame's static scene; let go where the static scene is not traced.
  pub(crate) fn update_trace(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
  ) {
    if !self.statics.is_traced() {
      self.drop_trace();

      return;
    }

    let trace: &mut StaticTrace = self.trace.get_or_insert_with(|| StaticTrace::new(device, queue));

    trace.update(device, queue, encoder, &self.statics);
  }

  /// Lets its acceleration structures go, where no view of it traces rays.
  pub(crate) fn drop_trace(&mut self) {
    self.trace = None;
  }

  /// Moves it to the time this frame is drawn at on the frames' clock, which everything living in it moves by until
  /// the world's frame says how long its level has played (`LevelClock::set_played`).
  pub(crate) fn set_now(&mut self, now: Instant) {
    self.clock.set_now(now);
  }

  /// The time this frame is drawn at, on the frames' clock.
  pub(crate) fn get_now(&self) -> Instant {
    self.clock.get_now()
  }

  /// How long it has played at this frame, its host's pauses left out: what its clouds, sway, water, lights and
  /// effects move by.
  pub(crate) fn get_time(&self) -> LevelTime {
    self.clock.get_time()
  }

  /// The frames' clock instant `time` after the level began opening; none if the platform clock overflows.
  pub(crate) fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.clock.get_instant(time)
  }

  /// Takes the feedback for the world since the last call: failed sectors and models, finished effects, readiness.
  /// Whether its skeletons are drawn is its viewports' to add.
  pub(crate) fn take_feedback(&mut self) -> RenderSceneFeedback {
    RenderSceneFeedback {
      sector_failures: std::mem::take(&mut self.sector_failures),
      model_failures: std::mem::take(&mut self.model_failures),
      finished_effects: self.particles.take_finished(),
      has_stood_ready: self.load.has_stood_ready(),
      is_skeleton_drawn: false,
    }
  }

  /// How far the level, the scene `id`, has loaded.
  pub(crate) fn describe_load(&self, id: RenderSceneId, textures: &TextureCache) -> RenderLoadReport {
    self.load.describe(id, &self.texture_slots, textures)
  }

  /// Whether everything the level opens with is resident, so it draws as it will.
  pub(crate) fn is_ready(&self, textures: &TextureCache) -> bool {
    self.load.is_ready(self.list_texture_slots(), textures)
  }

  /// Whether the level has yet to stand ready once. What it asks for after that, as a spawned model's textures, comes
  /// into a level being played, however unready it makes it.
  pub(crate) fn is_opening(&self) -> bool {
    !self.load.has_stood_ready()
  }

  /// What the level still waits for before it is ready, said for a log.
  pub(crate) fn describe_pending(&self, textures: &TextureCache) -> String {
    self.load.describe_pending(&self.texture_slots, textures)
  }

  /// What became of every texture the level's surfaces sample, then each the grass samples that none of them does.
  pub(crate) fn describe_textures(&self, textures: &TextureCache) -> Vec<RenderTextureReport> {
    let surfaces: BTreeSet<u32> = self.statics.surfaces.texture_slots.iter().copied().collect();
    let grass: BTreeSet<u32> = self
      .grass
      .list_texture_slots()
      .filter(|slot| !surfaces.contains(slot))
      .collect();

    let mut described: Vec<RenderTextureReport> = textures.describe(&surfaces, RenderTextureGroup::Surfaces);

    described.extend(textures.describe(&grass, RenderTextureGroup::Grass));
    described
  }

  /// A spawned object's bounding sphere in renderer space, once its model is in the scene.
  pub(crate) fn get_object_sphere(&self, object: u32) -> Option<Vec4> {
    self.statics.get_object_sphere(object)
  }

  /// Every environment slot it samples, so the cubes no scene samples can be freed.
  pub(crate) fn list_environment_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.statics.surfaces.environment_slots.iter().copied()
  }

  /// Every texture slot it samples, once for each of its parts sampling it, so the slots no scene samples can be freed.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .statics
      .surfaces
      .texture_slots
      .iter()
      .copied()
      .chain(self.grass.list_texture_slots())
      .chain(self.lights.list_texture_slots())
      .chain(self.particles.list_texture_slots())
  }
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::{Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, CameraView, RenderAssetSource, RenderContentKind, RenderFoliageSway, RenderGrassBender,
  RenderLighting, RenderLoadReport, RenderModel, RenderModelFailure, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderSceneUpdate, RenderSector, RenderSectorFailure, RenderTextureGroup, RenderTextureReport,
  RenderViewOptions, RenderViewportId, WeatherTextureKind,
};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::{LoadWorkers, StagingReservation};

use crate::frame::frame_upload::FrameUpload;
use crate::frame::scene_time::SceneTime;
use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::frame::time_slicing::time_slice_queue::TimeSliceQueue;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::ai_map::ai_map_level::AiMapLevel;
use crate::scene::level::grass::scene_grass::SceneGrass;
use crate::scene::level::lights::scene_lights::SceneLights;
use crate::scene::level::load::scene_backlog::SceneBacklog;
use crate::scene::level::load::scene_content_staging::SceneContentStaging;
use crate::scene::level::load::scene_geometry_staging::SceneGeometryStaging;
use crate::scene::level::load::scene_load::SceneLoad;
use crate::scene::level::load::scene_sector_staging::SceneSectorStaging;
use crate::scene::level::load::scene_staging_trim::SceneStagingTrim;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::particles::scene_particles::SceneParticles;
use crate::scene::level::scene_clock::SceneClock;
use crate::scene::level::wetness::level_wetness::LevelWetness;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;

mod scene_sectors;
mod scene_trace;
mod scene_updates;

/// Scene as the renderer holds it, shared by every view: static geometry, grass, lights, effects and motions, each only
/// where the world sends it.
///
/// The world streams the content and owns its files; the scene owns what is resident on the GPU and reports its
/// readiness and what it could not take in.
pub struct Scene {
  pub source: Arc<dyn RenderAssetSource>,
  /// Workers the level's loads run on (`RenderSceneFrame::workers`), sector staging and textures included.
  pub workers: LoadWorkers,
  pub grass: SceneGrass,
  /// AI map for the debug views; `None` until posted or on a level without one.
  pub ai_map: Option<AiMapLevel>,
  staged_ai_map: SceneContentStaging<Option<AiMapLevel>>,
  pub statics: StaticScene,
  /// Acceleration structures of the static geometry, kept only while a view traces rays; about 150 MB on a large level.
  pub trace: Option<StaticTrace>,
  /// Cubes the environment-mapped models mix toward, by environment slot from the second, with the cache generation
  /// they were read at.
  pub environments: (u64, Vec<String>),
  clock: SceneClock,
  pub lights: SceneLights,
  pub particles: SceneParticles,
  /// Milliseconds spent adding the last sector.
  sector_time: f32,
  /// Loading progress and its report.
  load: SceneLoad,
  /// Whether the world keeps the level only in case it opens again.
  is_released: bool,
  /// Time of the last frame a viewport showed the level; `None` before any.
  last_shown: Option<Instant>,
  /// Every texture slot the scene samples, each once, as of the last frame.
  texture_slots: Vec<u32>,
  /// Viewport whose camera drives the simulation, as named by the world.
  driver: Option<RenderViewportId>,
  /// Bones of every skinned object as segments, for the skeleton overlay.
  pub skeleton_segments: Arc<[(Vec3, Vec3)]>,
  /// Helper wires of the level objects, and the ascending ids of the sounding ones, which draw lit.
  pub helpers: LevelHelpers,
  staged_helpers: SceneContentStaging<LevelHelpers>,
  pub sounding: Vec<u32>,
  /// Sways of the grass, and the metres a second that gusts add to the wind that tilts the rain.
  pub grass_sway: [RenderFoliageSway; 2],
  pub rain_gust: f32,
  /// Places that stay dry in the rain, in `x` and `z`.
  pub dry_spots: Vec<Vec2>,
  /// Smoothed sky visibility of the driving camera, or `None` where it is not estimated.
  pub camera_sky_visibility: Option<f32>,
  /// Everything that bends the grass besides each view's camera.
  pub grass_benders: Vec<RenderGrassBender>,
  /// Wetness of the level and fill of its puddles, shared by every view.
  pub(super) wetness: LevelWetness,
  /// Time the particles are moved to this frame (`RenderSceneFrame::particle_time`).
  particle_time: Duration,
  /// Sectors and spawned models that failed since the last feedback to the world.
  sector_failures: Vec<RenderSectorFailure>,
  model_failures: Vec<RenderModelFailure>,
  /// Models with textures still loading, and those whose textures settled since the last feedback to the world.
  unsettled_models: Vec<ProxyHandle<RenderModel>>,
  settled_models: Vec<ProxyHandle<RenderModel>>,
  /// Posted updates waiting for their turn, in the order posted.
  updates: TimeSliceQueue<RenderSceneUpdate>,
  /// Posted sectors being staged on loader threads, and the staged ones in the order they finished.
  staging: SceneSectorStaging,
  geometry: SceneGeometryStaging,
  staging_trim: SceneStagingTrim,
  pending: TimeSliceQueue<(ProxyHandle<RenderSector>, StaticStagedSector, StagingReservation)>,
  /// Wait of the queued acceleration structure builds for their grant.
  trace_turn: TimeSliceTurn,
  /// Whether the driving viewport's host covers the picture (`RenderSceneFrame::is_covered`).
  is_covered: bool,
}

impl Scene {
  /// Render thread time a frame spends on posted updates and sectors while the level loads: half a frame at 60 frames a
  /// second.
  const LOADING_SLICE: Duration = Duration::from_millis(8);

  /// Creates the scene of `source` on its first frame, with its clock started at `opened` (`RenderSceneFrame::opened`).
  pub fn new(device: &wgpu::Device, source: Arc<dyn RenderAssetSource>, workers: LoadWorkers, opened: Instant) -> Self {
    // Taken first, so the load time includes making the scene.
    let made: Instant = Instant::now();
    let statics: StaticScene = StaticScene::new(device);

    Self {
      grass: SceneGrass::default(),
      ai_map: None,
      staged_ai_map: SceneContentStaging::default(),
      lights: SceneLights::new(),
      particles: SceneParticles::new(device),
      statics,
      trace: None,
      environments: (0, Vec::new()),
      clock: SceneClock::new(opened),
      sector_time: 0.0,
      load: SceneLoad::new(made),
      is_released: false,
      last_shown: None,
      texture_slots: Vec::new(),
      driver: None,
      skeleton_segments: Arc::from([]),
      helpers: LevelHelpers::default(),
      staged_helpers: SceneContentStaging::default(),
      sounding: Vec::new(),
      grass_sway: Default::default(),
      rain_gust: 0.0,
      dry_spots: Vec::new(),
      camera_sky_visibility: None,
      grass_benders: Vec::new(),
      wetness: LevelWetness::default(),
      particle_time: Duration::ZERO,
      sector_failures: Vec::new(),
      model_failures: Vec::new(),
      unsettled_models: Vec::new(),
      settled_models: Vec::new(),
      updates: TimeSliceQueue::new(),
      staging: SceneSectorStaging::new(),
      geometry: SceneGeometryStaging::new(),
      staging_trim: SceneStagingTrim::default(),
      pending: TimeSliceQueue::new(),
      trace_turn: TimeSliceTurn::default(),
      is_covered: false,
      source,
      workers,
    }
  }

  /// Applies a frame from the world: its updates, the sectors `scheduler` grants, motions, moving lights, static draws
  /// and the cubes its surfaces need.
  ///
  /// Sectors that fail are reported with the feedback. Acceleration structures are updated separately (`update_trace`,
  /// `drop_trace`).
  pub fn advance(
    &mut self,
    FrameUpload { device, encoder, .. }: FrameUpload<'_>,
    textures: &mut TextureCache,
    weather_textures: &mut WeatherTextureCache,
    scheduler: &mut TimeSliceScheduler,
    frame: RenderSceneFrame,
  ) {
    let RenderSceneFrame {
      source,
      workers,
      // The level's clock starts once, in `Scene::new`.
      opened: _,
      level_time,
      particle_time,
      driver,
      is_released,
      updates,
      streaming,
      skeleton_segments,
      grass_sway,
      rain_gust,
      light_states,
      motion_positions,
      camera_sky_visibility,
      sounding,
      grass_benders,
      is_covered,
    } = frame;

    // The world can move a scene to a new source of its level.
    self.source = source;
    self.workers = workers;
    self.is_released = is_released;

    if driver.is_some() {
      self.last_shown = Some(Instant::now());
    }

    // Set before the sectors are added, since it changes their pace.
    self.is_covered = is_covered;
    self.particle_time = particle_time;
    self.clock.set_played(level_time);

    let assets: Arc<dyn RenderAssetSource> = Arc::clone(&self.source);

    if self.environments.0 != textures.get_environments().get_generation() {
      self.environments = (
        textures.get_environments().get_generation(),
        textures.get_environments().list().to_vec(),
      );
    }

    // Only the cubes this scene samples are kept loaded; those of other scenes are bound as placeholders.
    for slot in self.statics.surfaces.list_environment_slots() {
      if let Some(reference) = textures.get_environments().get(slot) {
        weather_textures.request(reference, WeatherTextureKind::Cube, &assets);
      }
    }

    let mut context: StaticItemContext<'_> = StaticItemContext {
      device,
      encoder: &mut *encoder,
      textures: &mut *textures,
      source: &assets,
    };

    let slice: TimeSlice = TimeSlice::start(Self::LOADING_SLICE);

    self.post(&mut context, updates);
    self.apply_updates(&mut context, &slice);
    self.take_staged_parts();
    self.add_sectors(&mut context, &slice, scheduler);
    self.settle_models(textures);

    // Refilled in place to avoid a new allocation each frame.
    let mut slots: Vec<u32> = std::mem::take(&mut self.texture_slots);

    slots.clear();
    slots.extend(self.list_texture_slots());
    slots.sort_unstable();
    slots.dedup();
    self.texture_slots = slots;

    let staging: SceneBacklog = self.staging.get_backlog();
    let backlog: SceneBacklog = SceneBacklog {
      updates: self.updates.iter().count() as u32,
      sectors: self.pending.iter().count() as u32 + staging.sectors,
      bytes: self.pending.iter().map(|(_, staged, _)| staged.bytes).sum::<u64>() + staging.bytes,
      structures: self
        .trace
        .as_ref()
        .map_or(0, |trace| trace.count_unbuilt(&self.statics)),
      staged: self.list_staged(),
    };

    let was_ready: bool = self.load.has_been_ready();

    self.load.advance(streaming, backlog, &self.texture_slots, textures);

    // A level preloaded in play waits until it is shown, under a cover.
    if self.load.has_been_ready() && driver.is_some() {
      self.staging_trim.advance(&self.workers, textures.get_uploads());
    }

    // Without a view, nothing else reports the level as loaded, so the scene logs it once.
    if driver.is_none()
      && !was_ready
      && let Some(ready) = self.load.describe_ready(&self.texture_slots, textures)
    {
      log::info!("Level loaded with no viewport stands ready {ready}");
    }

    self.driver = driver;
    self.skeleton_segments = skeleton_segments;
    self.grass_sway = grass_sway;
    self.rain_gust = rain_gust;
    self.camera_sky_visibility = camera_sky_visibility;
    self.sounding = sounding;
    self.grass_benders = grass_benders;
    self.lights.set_states(light_states);
    self.helpers.follow(&motion_positions);

    xrf_profiler::scope!("prepare draws");

    self.statics.prepare_draws(device, encoder);
  }

  /// Returns the viewport whose camera drives the simulation, or `None` while no viewport shows the scene.
  pub fn get_driver(&self) -> Option<RenderViewportId> {
    self.driver
  }

  /// Returns the milliseconds spent adding the last sector.
  pub fn get_sector_time(&self) -> f32 {
    self.sector_time
  }

  /// Starts the frame's step from the driving view, once, before any view prepares.
  ///
  /// Starts the particle step on `pool`, which `SceneParticles::settle` joins, for the views that draw particles, whose
  /// frustums are `particle_frustums`. Also advances the wetness by the rain at the driving view.
  pub fn begin_frame(
    &mut self,
    driver: &CameraView,
    particle_frustums: Vec<CameraFrustum>,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
    pool: &ThreadPool,
  ) {
    let time: SceneTime = self.get_time();

    self
      .particles
      .start_simulation(driver.position, particle_frustums, self.particle_time, pool);
    self.wetness.advance(lighting, &options.features.rain, time);
  }

  /// Moves the scene to this frame's time on the frame clock, until the world's frame sets how long the level has
  /// played (`SceneClock::set_played`).
  pub fn set_now(&mut self, now: Instant) {
    self.clock.set_now(now);
  }

  /// Returns the time this frame is drawn at, on the frame clock.
  pub fn get_now(&self) -> Instant {
    self.clock.get_now()
  }

  /// Returns how long the level has played at this frame, without the host's pauses.
  pub fn get_time(&self) -> SceneTime {
    self.clock.get_time()
  }

  /// Returns the instant `time` after the level began opening, or `None` when the platform clock overflows.
  pub fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.clock.get_instant(time)
  }

  /// Takes the feedback for the world since the last call: failed sectors and models, models with settled textures,
  /// readiness. The viewports add whether its skeletons are drawn.
  ///
  /// The particle step is joined first, so the world finds its simulation at rest.
  pub fn take_feedback(&mut self) -> RenderSceneFeedback {
    self.particles.settle();

    RenderSceneFeedback {
      sector_failures: std::mem::take(&mut self.sector_failures),
      model_failures: std::mem::take(&mut self.model_failures),
      settled_models: std::mem::take(&mut self.settled_models),
      has_been_ready: self.load.has_been_ready(),
      is_skeleton_drawn: false,
      is_evicted: false,
    }
  }

  /// Reports the loading progress of the level, scene `id`.
  pub fn describe_load(&self, id: RenderSceneId, textures: &TextureCache) -> RenderLoadReport {
    self.load.describe(id, &self.texture_slots, textures)
  }

  /// Lists the kinds of content that the loader threads are still building.
  fn list_staged(&self) -> Vec<RenderContentKind> {
    [
      self.grass.is_staged().then_some(RenderContentKind::Grass),
      self.staged_helpers.is_staged().then_some(RenderContentKind::Helpers),
      self.staged_ai_map.is_staged().then_some(RenderContentKind::AiMap),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Returns whether the scene streams sectors, by this frame's progress, and so is worth showing before it is ready.
  pub fn has_sectors(&self) -> bool {
    self.load.has_sectors()
  }

  /// Returns whether everything the level opens with is resident.
  pub fn is_ready(&self, textures: &TextureCache) -> bool {
    self.load.is_ready(self.list_texture_slots(), textures)
  }

  /// Returns whether a frame prepared now may settle a cut: the level is ready, and what its load left is freed.
  pub fn is_settleable(&self, textures: &TextureCache) -> bool {
    self.is_ready(textures) && self.staging_trim.is_done()
  }

  /// Returns whether the level has not been ready once yet, within the time limit of `SceneLoad::is_opening`. Later
  /// requests, such as a spawned model's textures, do not count as opening.
  pub(crate) fn is_opening(&self) -> bool {
    self.load.is_opening()
  }

  /// Returns whether the driving viewport's host covers the picture (`RenderSceneFrame::is_covered`), so nothing drawn
  /// is seen.
  pub fn is_covered(&self) -> bool {
    self.is_covered
  }

  /// Returns whether the scene loads at the loading pace: while it opens for a driving viewport, or while its host
  /// covers the picture.
  ///
  /// Posted updates and sectors then share the render thread's loading slice, and the frame gets
  /// `TimeSliceBudget::LOADING`. A level opening without a driving viewport loads at the pace of play.
  pub fn is_loading(&self) -> bool {
    self.is_covered || (self.is_opening() && self.driver.is_some())
  }

  /// Returns whether the scene's views are not drawn, because it is opening under its host's cover.
  ///
  /// Once ready, the views draw again under the cover, which warms them before the host lifts it.
  pub fn is_drawing_skipped(&self) -> bool {
    self.is_covered && self.is_opening()
  }

  /// Describes what the level still waits for, for the log.
  pub fn describe_pending(&self, textures: &TextureCache) -> String {
    self.load.describe_pending(&self.texture_slots, textures)
  }

  /// Reports every texture the surfaces sample, then each one only the grass samples.
  pub fn describe_textures(&self, textures: &TextureCache) -> Vec<RenderTextureReport> {
    let surfaces: BTreeSet<u32> = self.statics.surfaces.list_texture_slots().collect();
    let grass: BTreeSet<u32> = self
      .grass
      .list_texture_slots()
      .filter(|slot| !surfaces.contains(slot))
      .collect();

    let mut described: Vec<RenderTextureReport> = textures.describe(&surfaces, RenderTextureGroup::Surfaces);

    described.extend(textures.describe(&grass, RenderTextureGroup::Grass));
    described
  }

  /// Returns a spawned object's bounding sphere in renderer space, or `None` before its model is in the scene.
  pub fn get_object_sphere(&self, object: u32) -> Option<Vec4> {
    self.statics.get_object_sphere(object)
  }

  /// Returns whether the world keeps the level only in case it opens again.
  pub fn is_released(&self) -> bool {
    self.is_released
  }

  /// Returns when a viewport last showed the level, or `None` if none has.
  pub fn get_last_shown(&self) -> Option<Instant> {
    self.last_shown
  }

  /// Returns the pack bytes of the resident sectors.
  pub fn get_sector_bytes(&self) -> u64 {
    self.load.get_resident_bytes()
  }

  /// Returns every environment slot the scene samples, repeats included, so unused cubes can be freed.
  pub fn list_environment_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.statics.surfaces.list_environment_slots()
  }

  /// Returns the texture slot of every part that samples one, repeats included, so unused slots can be freed.
  pub fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .statics
      .surfaces
      .list_texture_slots()
      .chain(self.grass.list_texture_slots())
      .chain(self.lights.list_texture_slots())
      .chain(self.particles.list_texture_slots())
  }
}

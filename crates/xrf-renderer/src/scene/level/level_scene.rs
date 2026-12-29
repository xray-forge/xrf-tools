use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_spawn::SpawnId;
use xrf_collections::{BTreeSet, HashMap, HashSet};
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{
  AmbientGust, CameraFrustum, CameraView, LevelPart, LevelParts, RenderAssetSource, RenderGrassBender,
  RenderLevelSource, RenderLighting, RenderLoadReport, RenderModelFailure, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderSceneUpdate, RenderSector, RenderSectorFailure, RenderTextureGroup, RenderTextureReport,
  RenderViewOptions, RenderViewportId, WeatherTextureKind,
};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::{LoadWorkers, StagingReservation};

use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::lighting::shadows::atlas::level_light_shadows::LevelLightShadows;
use crate::feature::lighting::shadows::atlas::light_shadow_needs::LightShadowNeeds;
use crate::feature::scene::ai_map::ai_map_level::AiMapLevel;
use crate::frame::frame_upload::FrameUpload;
use crate::frame::time_slicing::time_slice::TimeSlice;
use crate::frame::time_slicing::time_slice_queue::TimeSliceQueue;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::level_clock::LevelClock;
use crate::scene::level::level_grass::LevelGrass;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::load::level_backlog::LevelBacklog;
use crate::scene::level::load::level_geometry_staging::LevelGeometryStaging;
use crate::scene::level::load::level_load::LevelLoad;
use crate::scene::level::load::level_part_staging::LevelPartStaging;
use crate::scene::level::load::level_sector_staging::LevelSectorStaging;
use crate::scene::level::load::level_staging_trim::LevelStagingTrim;
use crate::scene::level::page::helpers::level_helpers::LevelHelpers;
use crate::scene::level::particles::level_particles::LevelParticles;
use crate::scene::level::scene_asks::SceneAsks;
use crate::scene::level::wetness::level_wetness::LevelWetness;
use crate::scene::static_scene::item::sector::static_staged_sector::StaticStagedSector;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;

mod level_scene_sectors;
mod level_scene_trace;
mod level_scene_updates;

/// Level as the renderer holds it, shared by every view: static geometry, grass, lights, effects and motions.
///
/// The world streams the level and owns its files; the scene owns what is resident on the GPU and reports its readiness
/// and what it could not take in.
pub(crate) struct LevelScene {
  pub source: Arc<dyn RenderLevelSource>,
  /// Workers the level's loads run on (`RenderSceneFrame::workers`), sector staging and textures included.
  pub workers: LoadWorkers,
  pub grass: LevelGrass,
  /// AI map for the debug views; `None` until posted or on a level without one.
  pub ai_map: Option<AiMapLevel>,
  staged_ai_map: LevelPartStaging<Option<AiMapLevel>>,
  pub statics: StaticScene,
  /// Acceleration structures of the static geometry, kept only while a view traces rays; about 150 MB on Zaton.
  pub trace: Option<StaticTrace>,
  /// Cubes the environment-mapped models mix toward, by environment slot from the second, with the cache generation
  /// they were read at.
  pub environments: (u64, Vec<String>),
  clock: LevelClock,
  pub lights: LevelLights,
  /// Shadow faces of the lights, shared by every view.
  pub light_shadows: LevelLightShadows,
  pub particles: LevelParticles,
  /// Milliseconds spent adding the last sector.
  sector_time: f32,
  /// Loading progress and its report.
  load: LevelLoad,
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
  staged_helpers: LevelPartStaging<LevelHelpers>,
  pub sounding: Vec<u32>,
  /// Wind of the ambient effects, visible share of each campfire's idle light, and the zones that run slow.
  pub gust: AmbientGust,
  pub campfire_shares: HashMap<SpawnId, f32>,
  pub slow_zones: HashSet<SpawnId>,
  /// Whether the lights of artefacts only a detector reveals are lit.
  pub is_detector_hidden_lit: bool,
  /// Smoothed hemi of the driving camera, or `None` where it is not estimated.
  pub camera_hemi: Option<f32>,
  /// Everything that bends the grass besides each view's camera.
  pub grass_benders: Vec<RenderGrassBender>,
  /// Wetness of the level and fill of its puddles, shared by every view.
  pub(super) wetness: LevelWetness,
  /// Engine time at this frame (`RenderSceneFrame::engine_time`), used to step and start particles.
  engine_time: Duration,
  /// Sectors and spawned models that failed since the last feedback to the world.
  sector_failures: Vec<RenderSectorFailure>,
  model_failures: Vec<RenderModelFailure>,
  /// Posted updates waiting for their turn, in the order posted.
  updates: TimeSliceQueue<RenderSceneUpdate>,
  /// Posted sectors being staged on loader threads, and the staged ones in the order they finished.
  staging: LevelSectorStaging,
  geometry: LevelGeometryStaging,
  staging_trim: LevelStagingTrim,
  pending: TimeSliceQueue<(ProxyHandle<RenderSector>, StaticStagedSector, StagingReservation)>,
  /// Wait of the queued acceleration structure builds for their grant.
  trace_turn: TimeSliceTurn,
  /// Whether the driving viewport's host covers the picture (`RenderSceneFrame::is_covered`).
  is_covered: bool,
}

impl LevelScene {
  /// Render thread time a frame spends on posted updates and sectors while the level loads: half a frame at 60 frames a
  /// second.
  const LOADING_SLICE: Duration = Duration::from_millis(8);

  /// Creates the scene of `source` on its first frame, with its clock started at `opened` (`RenderSceneFrame::opened`).
  pub(crate) fn new(
    device: &wgpu::Device,
    view_layout: &wgpu::BindGroupLayout,
    source: Arc<dyn RenderLevelSource>,
    workers: LoadWorkers,
    opened: Instant,
  ) -> Self {
    // Taken first, so the load time includes making the scene.
    let made: Instant = Instant::now();
    let statics: StaticScene = StaticScene::new(device);

    Self {
      grass: LevelGrass::default(),
      ai_map: None,
      staged_ai_map: LevelPartStaging::default(),
      lights: LevelLights::new(),
      light_shadows: LevelLightShadows::new(device, view_layout),
      particles: LevelParticles::new(device),
      statics,
      trace: None,
      environments: (0, Vec::new()),
      clock: LevelClock::new(opened),
      sector_time: 0.0,
      load: LevelLoad::new(made),
      is_released: false,
      last_shown: None,
      texture_slots: Vec::new(),
      driver: None,
      skeleton_segments: Arc::from([]),
      helpers: LevelHelpers::default(),
      staged_helpers: LevelPartStaging::default(),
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
      updates: TimeSliceQueue::new(),
      staging: LevelSectorStaging::new(),
      geometry: LevelGeometryStaging::new(),
      staging_trim: LevelStagingTrim::default(),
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
  pub(crate) fn advance(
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
      // The level's clock starts once, in `LevelScene::new`.
      opened: _,
      level_time,
      engine_time,
      driver,
      is_released,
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

    // Refilled in place to avoid a new allocation each frame.
    let mut slots: Vec<u32> = std::mem::take(&mut self.texture_slots);

    slots.clear();
    slots.extend(self.list_texture_slots());
    slots.sort_unstable();
    slots.dedup();
    self.texture_slots = slots;

    let staging: LevelBacklog = self.staging.get_backlog();
    let backlog: LevelBacklog = LevelBacklog {
      updates: self.updates.iter().count() as u32,
      sectors: self.pending.iter().count() as u32 + staging.sectors,
      bytes: self.pending.iter().map(|(_, staged, _)| staged.bytes).sum::<u64>() + staging.bytes,
      structures: self
        .trace
        .as_ref()
        .map_or(0, |trace| trace.count_unbuilt(&self.statics)),
      staged: LevelParts::NONE
        .with_if(LevelPart::Grass, self.grass.is_staged())
        .with_if(LevelPart::Helpers, self.staged_helpers.is_staged())
        .with_if(LevelPart::AiMap, self.staged_ai_map.is_staged()),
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
    self.gust = gust;
    self.campfire_shares = campfire_shares;
    self.slow_zones = slow_zones;
    self.is_detector_hidden_lit = is_detector_hidden_lit;
    self.camera_hemi = camera_hemi;
    self.sounding = sounding;
    self.grass_benders = grass_benders;
    self.lights.begin_frame(&motions);
    self.helpers.follow(&motions);

    xrf_profiler::scope!("prepare draws");

    self.statics.prepare_draws(device, encoder);
  }

  /// Returns the viewport whose camera drives the simulation, or `None` while no viewport shows the scene.
  pub(crate) fn get_driver(&self) -> Option<RenderViewportId> {
    self.driver
  }

  /// Returns the milliseconds spent adding the last sector.
  pub(crate) fn get_sector_time(&self) -> f32 {
    self.sector_time
  }

  /// Starts the frame's step from the actor's view, once, before any view prepares.
  ///
  /// Starts the particle step on `pool`, which [`Self::settle`] joins, counting an effect as in view when any of
  /// `frustums` reaches it. Also advances the wetness by the rain at the actor.
  pub(crate) fn begin_frame(
    &mut self,
    actor: &CameraView,
    frustums: Vec<CameraFrustum>,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
    pool: &ThreadPool,
  ) {
    let time: LevelTime = self.get_time();

    self
      .particles
      .start_simulation(actor, frustums, options, self.engine_time, pool);
    self.wetness.advance(lighting, &options.features.rain, time);
  }

  /// Settles the shadow faces every view asked for, the driving view's first, and joins the particle step.
  ///
  /// Runs after every view has prepared its frame and before any finishes it, since each view then fills its particle
  /// quads.
  pub(crate) fn settle<'a>(&mut self, views: impl IntoIterator<Item = &'a SceneAsks>) {
    let lights: Vec<&LightAsks> = views.into_iter().map(|asks| &asks.lights).collect();

    {
      xrf_profiler::scope!("settle light shadows");

      self.light_shadows.settle(&lights, &self.lights, &self.statics);
    }

    self.particles.settle();
  }

  /// Offers `scheduler` the shadow faces that still need a draw this frame.
  pub(crate) fn offer_shadows(&mut self, scheduler: &mut TimeSliceScheduler) {
    self.light_shadows.offer(scheduler);
  }

  /// Forgets the shadow faces drawn this frame, when the frame was not submitted.
  pub(crate) fn abandon_shadows(&mut self) {
    self.light_shadows.abandon_frame();
  }

  /// Moves the scene to this frame's time on the frame clock, until the world's frame sets how long the level has
  /// played (`LevelClock::set_played`).
  pub(crate) fn set_now(&mut self, now: Instant) {
    self.clock.set_now(now);
  }

  /// Returns the time this frame is drawn at, on the frame clock.
  pub(crate) fn get_now(&self) -> Instant {
    self.clock.get_now()
  }

  /// Returns how long the level has played at this frame, without the host's pauses.
  pub(crate) fn get_time(&self) -> LevelTime {
    self.clock.get_time()
  }

  /// Returns the instant `time` after the level began opening, or `None` when the platform clock overflows.
  pub(crate) fn get_instant(&self, time: Duration) -> Option<Instant> {
    self.clock.get_instant(time)
  }

  /// Takes the feedback for the world since the last call: failed sectors and models, finished effects, readiness. The
  /// viewports add whether its skeletons are drawn.
  pub(crate) fn take_feedback(&mut self) -> RenderSceneFeedback {
    RenderSceneFeedback {
      sector_failures: std::mem::take(&mut self.sector_failures),
      model_failures: std::mem::take(&mut self.model_failures),
      finished_effects: self.particles.take_finished(),
      has_been_ready: self.load.has_been_ready(),
      is_skeleton_drawn: false,
      is_evicted: false,
    }
  }

  /// Reports the loading progress of the level, scene `id`.
  pub(crate) fn describe_load(&self, id: RenderSceneId, textures: &TextureCache) -> RenderLoadReport {
    self.load.describe(id, &self.texture_slots, textures)
  }

  /// Makes the light shadow atlases of a level opening under its host's cover ahead on its loader threads, so its first
  /// drawn frame finds them.
  pub(crate) fn stage_light_shadows(&mut self, device: &wgpu::Device) {
    if !self.is_drawing_skipped() {
      return;
    }

    self.light_shadows.stage_maps(
      device,
      &self.workers,
      LightShadowNeeds {
        is_swaying: !self.statics.list_swaying().is_empty(),
        is_casting: self.grass.is_staged() || self.grass.get_level().is_some(),
      },
    );
  }

  /// Returns whether everything the level opens with is resident.
  pub(crate) fn is_ready(&self, textures: &TextureCache) -> bool {
    self.load.is_ready(self.list_texture_slots(), textures)
  }

  /// Returns whether a frame prepared now may settle a cut: the level is ready, and what its load left is freed.
  pub(crate) fn is_settleable(&self, textures: &TextureCache) -> bool {
    self.is_ready(textures) && self.staging_trim.is_done()
  }

  /// Returns whether the level has not been ready once yet, within the time limit of `LevelLoad::is_opening`. Later
  /// requests, such as a spawned model's textures, do not count as opening.
  pub(crate) fn is_opening(&self) -> bool {
    self.load.is_opening()
  }

  /// Returns whether the driving viewport's host covers the picture (`RenderSceneFrame::is_covered`), so nothing drawn
  /// is seen.
  pub(crate) fn is_covered(&self) -> bool {
    self.is_covered
  }

  /// Returns whether the scene loads at the loading pace: while it opens for a driving viewport, or while its host
  /// covers the picture.
  ///
  /// Posted updates and sectors then share the render thread's loading slice, and the frame gets
  /// `TimeSliceBudget::LOADING`. A level opening without a driving viewport loads at the pace of play.
  pub(crate) fn is_loading(&self) -> bool {
    self.is_covered || (self.is_opening() && self.driver.is_some())
  }

  /// Returns whether the scene's views are not drawn, because it is opening under its host's cover.
  ///
  /// Once ready, the views draw again under the cover, which warms them before the host lifts it.
  pub(crate) fn is_drawing_skipped(&self) -> bool {
    self.is_covered && self.is_opening()
  }

  /// Describes what the level still waits for, for the log.
  pub(crate) fn describe_pending(&self, textures: &TextureCache) -> String {
    self.load.describe_pending(&self.texture_slots, textures)
  }

  /// Reports every texture the surfaces sample, then each one only the grass samples.
  pub(crate) fn describe_textures(&self, textures: &TextureCache) -> Vec<RenderTextureReport> {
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
  pub(crate) fn get_object_sphere(&self, object: u32) -> Option<Vec4> {
    self.statics.get_object_sphere(object)
  }

  /// Returns whether the world keeps the level only in case it opens again.
  pub(crate) fn is_released(&self) -> bool {
    self.is_released
  }

  /// Returns when a viewport last showed the level, or `None` if none has.
  pub(crate) fn get_last_shown(&self) -> Option<Instant> {
    self.last_shown
  }

  /// Returns the pack bytes of the resident sectors.
  pub(crate) fn get_sector_bytes(&self) -> u64 {
    self.load.get_resident_bytes()
  }

  /// Returns every environment slot the scene samples, repeats included, so unused cubes can be freed.
  pub(crate) fn list_environment_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self.statics.surfaces.list_environment_slots()
  }

  /// Returns the texture slot of every part that samples one, repeats included, so unused slots can be freed.
  pub(crate) fn list_texture_slots(&self) -> impl Iterator<Item = u32> + '_ {
    self
      .statics
      .surfaces
      .list_texture_slots()
      .chain(self.grass.list_texture_slots())
      .chain(self.lights.list_texture_slots())
      .chain(self.particles.list_texture_slots())
  }
}

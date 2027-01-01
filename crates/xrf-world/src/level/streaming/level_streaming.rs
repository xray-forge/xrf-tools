use std::sync::Arc;
use std::time::Instant;

use xrf_collections::HashMap;
use xrf_math::glam::Vec2;
use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderLevelAiMap, RenderLevelGrass, RenderLevelHelpers, RenderLevelPart, RenderLoadFailure,
  RenderModel, RenderModelFailure, RenderPlacedLight, RenderSceneUpdate, RenderSector, RenderSectorFailure,
  RenderStreamingProgress,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;
use xrf_visual::LightDescription;

use crate::contract::level::world_level_findings::WorldLevelFindings;
use crate::contract::level::world_sector_skip::WorldSectorSkip;
use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_sector::WorldSector;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::lights::level_lights::LevelLights;
use crate::level::loading::level_loader::LevelLoader;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::objects::level_objects::LevelObjects;
use crate::level::streaming::posted_sector::PostedSector;
use crate::level::streaming::streaming_context::StreamingContext;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Streams a level into its scene: sectors, objects, lights, grass, helpers and the AI map, read on the workers.
///
/// Sectors are posted as soon as they are packed, and the scene paces how fast it takes them in.
pub(crate) struct LevelStreaming {
  source: Arc<dyn WorldLevelSource>,
  sectors: LevelLoader,
  /// Scene objects, from the level's spawn or a host's provider.
  objects: LevelObjects,
  lights: LoaderOnce<Vec<LightDescription>>,
  grass: LoaderOnce<Option<RenderLevelGrass>>,
  helpers: LoaderOnce<RenderLevelHelpers>,
  ai_map: LoaderOnce<Option<RenderLevelAiMap>>,
  /// Lights of the level itself in the scene.
  placed_lights: Vec<ProxyHandle<RenderPlacedLight>>,
  sector_handles: ProxyAllocator<RenderSector>,
  posted: HashMap<ProxyHandle<RenderSector>, PostedSector>,
  /// Sectors that could not be read or taken in, and the drawables the packer left out of the others.
  failed_sectors: Vec<RenderLoadFailure>,
  skipped: Vec<WorldSectorSkip>,
  surfaces: SurfaceTally,
  /// Time the level began opening, from which the load is timed.
  started: Instant,
}

impl LevelStreaming {
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      sectors: LevelLoader::start(Arc::clone(&source), workers),
      objects: LevelObjects::start(Arc::clone(&source), workers),
      lights: Self::read_lights(&source, workers),
      grass: Self::read_grass(&source, workers),
      helpers: Self::read_helpers(&source, workers),
      ai_map: Self::read_ai_map(&source, workers),
      placed_lights: Vec::new(),
      sector_handles: ProxyAllocator::new(),
      posted: HashMap::new(),
      failed_sectors: Vec::new(),
      skipped: Vec::new(),
      surfaces: SurfaceTally::default(),
      started: Instant::now(),
      source,
    }
  }

  /// Reads the level's lights on the workers.
  fn read_lights(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<Vec<LightDescription>> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "lights",
      &source.launch_inputs(workers, WorldLevelRead::Lights),
      move || {
        source
          .read_lights()
          .inspect_err(|error| log::error!("The level's lights cannot be drawn: {error}"))
          .ok()
      },
    )
  }

  /// Reads the level's grass on the workers.
  fn read_grass(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<Option<RenderLevelGrass>> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "grass",
      &source.launch_inputs(workers, WorldLevelRead::Grass),
      move || {
        source
          .read_grass()
          .inspect_err(|error| log::warn!("The level's grass cannot be drawn: {error}"))
          .ok()
      },
    )
  }

  /// Reads the level objects drawn as helpers on the workers.
  fn read_helpers(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<RenderLevelHelpers> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "helpers",
      &source.launch_inputs(workers, WorldLevelRead::Helpers),
      move || {
        source
          .read_helpers()
          .inspect_err(|error| log::warn!("The level's helpers cannot be drawn: {error}"))
          .ok()
      },
    )
  }

  /// Reads the level's AI map on the workers.
  fn read_ai_map(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<Option<RenderLevelAiMap>> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "ai map",
      &source.launch_inputs(workers, WorldLevelRead::AiMap),
      move || {
        source
          .read_ai_map()
          .inspect_err(|error| log::warn!("The level's AI map cannot be shown: {error}"))
          .ok()
      },
    )
  }

  pub(crate) fn get_source(&self) -> &Arc<dyn WorldLevelSource> {
    &self.source
  }

  /// Switches to `source`, a newer source of the same level, and reads again the spawn, helpers, lights or grass that
  /// `reload` names.
  ///
  /// Posted sectors stay, and those being read finish from their old source.
  pub(crate) fn follow(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    source: Arc<dyn WorldLevelSource>,
    reload: LevelParts,
    workers: &LoadWorkers,
  ) {
    self.source = source;

    if reload.contains(LevelPart::Spawn) {
      self.objects.reload(updates, animation, Arc::clone(&self.source));
    }

    // Helpers cover both spawned and placed level objects.
    if reload.contains(LevelPart::Helpers) {
      self.helpers = Self::read_helpers(&self.source, workers);
    }

    if reload.contains(LevelPart::Lights) {
      self.lights = Self::read_lights(&self.source, workers);
    }

    // The bones that object lights hang on are of the spawn's visuals.
    if reload.contains(LevelPart::Lights) || reload.contains(LevelPart::Spawn) {
      self.objects.reload_lights(&self.source);
    }

    if reload.contains(LevelPart::Grass) {
      self.grass = Self::read_grass(&self.source, workers);
    }

    if reload.contains(LevelPart::AiMap) {
      self.ai_map = Self::read_ai_map(&self.source, workers);
    }
  }

  /// Records the sectors and models the scene refused, and forgets them.
  pub(crate) fn take_failures(
    &mut self,
    animation: &mut LevelAnimation,
    failures: Vec<RenderSectorFailure>,
    model_failures: Vec<RenderModelFailure>,
  ) {
    self.objects.forget_failed_models(animation, model_failures);

    for failure in failures {
      if let Some(posted) = self.posted.remove(&failure.handle) {
        self.sector_handles.free(failure.handle);
        self.failed_sectors.push(RenderLoadFailure {
          name: posted.sector.to_string(),
          reason: failure.reason,
        });
      }
    }
  }

  /// Places the objects of `provider` instead of the level's spawn from the next frame on.
  pub(crate) fn set_provider(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    provider: Arc<dyn WorldObjectProvider>,
  ) {
    self.objects.set_provider(updates, animation, provider);
  }

  /// Reads `models` before the objects that use them arrive (`LevelObjects`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.objects.preload_models(models);
  }

  /// Reads `lights` before the objects that give them arrive (`LevelObjects`).
  pub(crate) fn preload_lights(&mut self, lights: &[WorldObjectLight]) {
    self.objects.preload_lights(lights);
  }

  /// Sets whether a viewport shows the scene; only then are its host's objects read (`LevelObjects`).
  pub(crate) fn set_shown(&mut self, is_shown: bool) {
    self.objects.set_shown(is_shown);
  }

  /// Sets whether the host covers the picture, so models are posted at load pace and objects placed before they can be
  /// drawn whole (`LevelObjects`).
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.objects.set_covered(is_covered);
  }

  /// Sets whether the level has opened, after which an object is placed only once it can be drawn whole
  /// (`LevelObjects`).
  pub(crate) fn set_opened(&mut self, is_opened: bool) {
    self.objects.set_opened(is_opened);
  }

  /// Takes in the models whose textures the scene uploaded or failed.
  pub(crate) fn settle_models(&mut self, settled: &[ProxyHandle<RenderModel>]) {
    self.objects.settle_models(settled);
  }

  /// Posts this frame's changes: objects placed, removed and lit, lights and grass once read, and finished sectors.
  ///
  /// `placed` places the level's lights and those that the objects give.
  pub(crate) fn stream(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    context: StreamingContext<'_>,
    placed: &mut LevelLights,
  ) {
    xrf_profiler::scope!("stream level");

    if let Some(grass) = self.grass.take() {
      updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Grass(grass)));
    }

    if let Some(ai_map) = self.ai_map.take() {
      updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::AiMap(ai_map)));
    }

    if let Some(helpers) = self.helpers.take() {
      updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Helpers(helpers)));
    }

    if let Some(lights) = self.lights.take() {
      self.place_lights(updates, placed, lights);
    }

    let LoadedSectors { size, loads } = self.sectors.poll();

    if let Some(size) = size {
      updates.push(RenderSceneUpdate::ReserveGeometry(size));
    }

    for SectorLoad { sector, pack } in loads {
      match pack {
        Ok(PackedSector {
          packed: WorldSector {
            sector: packed,
            skipped,
          },
          tally,
        }) => {
          let handle: ProxyHandle<RenderSector> = self.sector_handles.allocate();

          self
            .skipped
            .extend(skipped.into_iter().map(|skip| WorldSectorSkip { sector, skip }));
          self.surfaces.merge(tally);
          self.posted.insert(
            handle,
            PostedSector {
              sector,
              bytes: packed.get_bytes(),
            },
          );
          updates.push(RenderSceneUpdate::AddSector {
            handle,
            sector: Box::new(packed),
          });
        }
        Err(reason) => self.failed_sectors.push(RenderLoadFailure {
          name: sector.to_string(),
          reason,
        }),
      }
    }

    self.objects.stream(updates, animation, context, placed);
  }

  /// Places `lights`, the level's own, instead of those read before, and keeps the ground dry around its campfires.
  fn place_lights(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    placed: &mut LevelLights,
    lights: Vec<LightDescription>,
  ) {
    log::info!("The level places {} local lights", lights.len());

    for handle in self.placed_lights.drain(..) {
      placed.remove(updates, handle);
    }

    updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::DrySpots(
      lights
        .iter()
        .filter(|light| light.source.get_campfire().is_some())
        .map(|light| Vec2::new(light.position.x, light.position.z))
        .collect(),
    )));

    for light in lights {
      let handle: ProxyHandle<RenderPlacedLight> = placed.allocate();

      placed.place(updates, handle, light);
      self.placed_lights.push(handle);
    }
  }

  /// Returns the level's streaming progress.
  pub(crate) fn get_progress(&self) -> RenderStreamingProgress {
    let sectors: u32 = self.posted.len() as u32;
    let sectors_total: u32 = self.sectors.get_total();
    let (models, models_total): (u32, u32) = self.objects.count_models();

    RenderStreamingProgress {
      started: Some(self.started),
      sectors,
      sectors_total,
      models,
      models_total,
      done: LevelParts::NONE
        .with_if(
          LevelPart::Sectors,
          sectors + self.failed_sectors.len() as u32 == sectors_total,
        )
        .with_if(LevelPart::Spawn, self.objects.is_done())
        .with_if(LevelPart::Lights, !self.lights.is_pending())
        .with_if(LevelPart::Grass, !self.grass.is_pending()),
      bytes: self.posted.values().map(|posted| posted.bytes).sum(),
      // Filled in from the level's animation (`WorldLevel::get_progress`).
      skeletons: 0,
    }
  }

  /// Returns the scene's objects.
  pub(crate) fn get_objects(&self) -> &LevelObjects {
    &self.objects
  }

  /// Measures the geometry each shader table entry draws in the resident sectors.
  pub(crate) fn measure_surfaces(&self) -> Vec<WorldSurfaceGeometry> {
    self.surfaces.list()
  }

  /// Returns the parts of the level that could not be drawn as asked so far.
  pub(crate) fn describe_findings(&self) -> WorldLevelFindings {
    WorldLevelFindings {
      skipped: self.skipped.clone(),
      sectors: self.failed_sectors.clone(),
      models: self.objects.list_failures(),
    }
  }
}

use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  LevelPart, LevelParts, RenderLevelAiMap, RenderLevelDetails, RenderLevelHelpers, RenderLevelPart, RenderLoadFailure,
  RenderModelFailure, RenderSceneUpdate, RenderSector, RenderSectorFailure, RenderStreamingProgress,
};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_streaming::LoadWorkers;
use xrf_visual::LightsDescription;

use crate::contract::level::world_level_findings::WorldLevelFindings;
use crate::contract::level::world_sector_skip::WorldSectorSkip;
use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::loading::level_loader::LevelLoader;
use crate::level::loading::loaded_sectors::LoadedSectors;
use crate::level::loading::loader_once::LoaderOnce;
use crate::level::loading::packed_sector::PackedSector;
use crate::level::loading::sector_load::SectorLoad;
use crate::level::streaming::objects::level_objects::LevelObjects;
use crate::level::streaming::posted_sector::PostedSector;
use crate::level::streaming::spawn_filter::SpawnFilter;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Streams a level into its scene: sectors, spawned objects, lights, grass, helpers and AI map, read on workers and
/// posted with failures. Sectors are posted as they are packed, the scene pacing how fast it takes them in.
pub(crate) struct LevelStreaming {
  source: Arc<dyn WorldLevelSource>,
  sectors: LevelLoader,
  /// Scene objects, from the level's spawn or a host's provider.
  objects: LevelObjects,
  lights: LoaderOnce<LightsDescription>,
  grass: LoaderOnce<Option<RenderLevelDetails>>,
  helpers: LoaderOnce<RenderLevelHelpers>,
  ai_map: LoaderOnce<Option<RenderLevelAiMap>>,
  /// The campfires and the object motions the lights follow, by the campfires' ids and the motions' names.
  light_campfires: Vec<u16>,
  light_motions: Vec<String>,
  sector_handles: ProxyAllocator<RenderSector>,
  posted: HashMap<ProxyHandle<RenderSector>, PostedSector>,
  /// The sectors that could not be read or taken in, and the drawables the packer left out of those that were.
  failed_sectors: Vec<RenderLoadFailure>,
  skipped: Vec<WorldSectorSkip>,
  surfaces: SurfaceTally,
  /// When it began opening the level, which the load is timed from.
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
      light_campfires: Vec::new(),
      light_motions: Vec::new(),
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
  fn read_lights(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<LightsDescription> {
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
  fn read_grass(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<Option<RenderLevelDetails>> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "grass",
      &source.launch_inputs(workers, WorldLevelRead::Details),
      move || {
        source
          .read_details()
          .inspect_err(|error| log::warn!("The level's grass cannot be drawn: {error}"))
          .ok()
      },
    )
  }

  /// Reads the level objects the viewer draws helpers for on the workers.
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

  /// Streams on from `source`, a next source of the same level. Posted sectors stay and those being read finish from
  /// their old source; the spawn, helpers, lights or grass `reload` names are read again and replace what is drawn.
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

    // The helpers cover spawned and placed level objects alike.
    if reload.contains(LevelPart::Helpers) {
      self.helpers = Self::read_helpers(&self.source, workers);
    }

    if reload.contains(LevelPart::Lights) {
      self.lights = Self::read_lights(&self.source, workers);
    }

    if reload.contains(LevelPart::Grass) {
      self.grass = Self::read_grass(&self.source, workers);
    }

    if reload.contains(LevelPart::AiMap) {
      self.ai_map = Self::read_ai_map(&self.source, workers);
    }
  }

  /// Records the sectors and the spawned models the scene could not take in of the posts before, forgetting them.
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

  /// Places what `provider` returns instead of the level's spawn from the next frame.
  pub(crate) fn set_provider(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    provider: Arc<dyn WorldObjectProvider>,
  ) {
    self.objects.set_provider(updates, animation, provider);
  }

  /// Reads `models` ahead of the objects that will stand as them (`LevelObjects`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.objects.preload_models(models);
  }

  /// Says whether a viewport shows its scene, which alone reads its host's objects (`LevelObjects`).
  pub(crate) fn set_shown(&mut self, is_shown: bool) {
    self.objects.set_shown(is_shown);
  }

  /// Says whether its host covers the picture, so its objects' models come in at a load's pace (`LevelObjects`).
  pub(crate) fn set_covered(&mut self, is_covered: bool) {
    self.objects.set_covered(is_covered);
  }

  /// Posts this frame's changes at `now`, `step` after the last on the engine's clock: objects placed, removed and lit
  /// per origin and `hidden`, lights and grass once read, and some finished sectors.
  pub(crate) fn stream(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    animation: &mut LevelAnimation,
    now: Instant,
    step: Duration,
    hidden: SpawnFilter<'_>,
  ) {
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
      self.light_campfires = lights
        .lights
        .iter()
        .filter_map(|light| light.source.get_campfire())
        .collect();
      self.light_motions = lights
        .lights
        .iter()
        .filter_map(|light| light.source.get_motion().map(|motion| motion.name.clone()))
        .collect();
      updates.push(RenderSceneUpdate::SetPart(RenderLevelPart::Lights(lights)));
    }

    let LoadedSectors { size, loads } = self.sectors.poll();

    if let Some(size) = size {
      updates.push(RenderSceneUpdate::ReserveGeometry(size));
    }

    for SectorLoad { sector, pack } in loads {
      match pack {
        Ok(PackedSector { sector: packed, tally }) => {
          let handle: ProxyHandle<RenderSector> = self.sector_handles.allocate();

          self
            .skipped
            .extend(packed.package.description.skipped.iter().map(|skip| WorldSectorSkip {
              sector,
              skip: skip.clone(),
            }));
          self.surfaces.merge(tally);
          self.posted.insert(
            handle,
            PostedSector {
              sector,
              bytes: packed.package.buffer.len() as u64,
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

    self.objects.stream(updates, animation, now, step, hidden);
  }

  /// How far the level has streamed into its scene.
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
      // The level's animation reads them (`WorldLevel::get_progress`).
      skeletons: 0,
    }
  }

  /// The campfires the level's lights follow, by their ids.
  pub(crate) fn list_light_campfires(&self) -> &[u16] {
    &self.light_campfires
  }

  /// The object motions the level's lights follow, by their names.
  pub(crate) fn list_light_motions(&self) -> &[String] {
    &self.light_motions
  }

  /// The scene's objects, from the level's spawn or a host's provider.
  pub(crate) fn get_objects(&self) -> &LevelObjects {
    &self.objects
  }

  /// How much each shader table entry draws across the sectors streamed in.
  pub(crate) fn measure_surfaces(&self) -> Vec<WorldSurfaceGeometry> {
    self.surfaces.list()
  }

  /// What the level could not draw the way it asked, so far.
  pub(crate) fn describe_findings(&self) -> WorldLevelFindings {
    WorldLevelFindings {
      skipped: self.skipped.clone(),
      sectors: self.failed_sectors.clone(),
      models: self.objects.list_failures(),
    }
  }
}

use std::sync::Arc;

use xray_anm::AnmFile;
use xray_chunk::InMemoryChunkDataSource;
use xray_level::{LevelGeomSource, LevelSector, LevelSectorComposition, LevelVisualsChunk};
use xrf_audio::{AudioAssetSource, AudioSceneGeometry, AudioSceneProducer};
use xrf_engine_target::XrayEngine;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::{
  LevelCollisionPart, LevelDetailsInputs, LevelDetailsPart, LevelEnvironment, LevelEnvironmentPart, LevelGeometryPart,
  LevelGraphPart, LevelLightsPart, LevelObjectMotionsPart, LevelPlacementsPart, LevelSectionsPart, LevelSpawnPart,
  LevelSpawnVisualsPart, LevelSurfacesPart, LevelTextureReference, LevelTexturesPart, LevelWeatherPart,
  PackedLevelLights, PackedObjectLights, SelectedLevel,
};
use xrf_ltx::Ltx;
use xrf_material::Material;
use xrf_material_xray_import::XraySurfaceDescriptor;
use xrf_math::Aabb;
use xrf_particles::{ParticleCollider, ParticleEngineProfile};
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelAiMap, RenderLevelGrass, RenderLevelHelpers, RenderLevelSource, RenderLoadFailure,
  RenderTextureSequence, StaticSectorSize,
};
use xrf_renderer_host::TextureResolver;
use xrf_renderer_xray_import::{ImportedSector, XrayGrassImport, XraySectorImport, XraySectorSize};
use xrf_session::{SessionPartId, SessionSnapshot};
use xrf_streaming::{LoadNode, LoadWorkers};
use xrf_vfs::{XraySearch, XrayVfsHost};
use xrf_visual::{AnimatedSkeleton, HemiEstimator, LightDescription, VisualPoser};
use xrf_world::{
  WorldLevelParticles, WorldLevelRead, WorldLevelSounds, WorldLevelSource, WorldLevelSpawn, WorldLevelWeather,
  WorldLevelZones, WorldModelSkeleton, WorldObjectLight, WorldSector, WorldSound, WorldSoundSink, WorldSpawnModel,
  WorldSpawnModels,
};

use crate::objects::LevelObjectsDescription;
use crate::parts::{LevelAiMapPart, LevelHemiPart, LevelParticlesPart, NamedSpawnVisual, PackedLevelParticles};
use crate::render::level_input_build::LevelInputBuild;
use crate::render::level_inputs::LevelInputs;
use crate::render::spawn_model_pose::SpawnModelPose;
use crate::render::{LevelAudio, LevelParticleCollider, LevelRenderParts, convert_texture_reference};
use crate::report::LevelPresentationReport;
use crate::sound::{
  LevelSoundAssets, LevelSoundEmitters, LevelSoundFilesPart, LevelSoundGeometry, LevelSoundSink, LevelWorldSounds,
};
use crate::spawn::{LevelSpawnRender, LevelSpawnZones};
use crate::weather::LevelWorldWeather;

/// Materials of the drawn shader table and the textures they bind.
struct DrawnSurfaces {
  materials: Arc<Vec<Material>>,
  textures: Arc<Vec<LevelTextureReference>>,
}

/// Open level drawn by the native renderer and played by the world, reading through the roots it was opened with.
///
/// [`LevelRenderParts`] maps its session parts to the scene.
pub struct LevelRenderSource {
  level: Arc<SessionSnapshot<SelectedLevel>>,
  host: Arc<XrayVfsHost>,
  /// Materials of the drawn snapshot's shader table.
  materials: Arc<Vec<Material>>,
  /// Texture resolutions, shared by the session's later sources.
  ///
  /// Surface textures are resolved at open, those of lights, details, models and particles once read, others on
  /// request.
  textures: Arc<TextureResolver>,
  /// Audio the level plays through; `None` for a silent one.
  audio: Option<LevelAudio>,
  /// Whether the level's AI map is read, for the debug views that show it.
  has_ai_map: bool,
  /// Whether the helpers of the level's objects are read.
  has_helpers: bool,
  /// Whether the lamps of the level's spawn light it.
  has_lamps: bool,
  /// Launched builds of the snapshot's parts.
  inputs: LevelInputs,
}

impl LevelRenderSource {
  /// Creates a source drawing `level` with its parts' materials and textures, playing sound through `audio`.
  pub fn new(level: Arc<SessionSnapshot<SelectedLevel>>, host: Arc<XrayVfsHost>, audio: LevelAudio) -> Self {
    Self::create(level, host, Some(audio))
  }

  /// Creates a source drawing `level` without sound, for a host that only takes pictures.
  pub fn new_silent(level: Arc<SessionSnapshot<SelectedLevel>>, host: Arc<XrayVfsHost>) -> Self {
    Self::create(level, host, None)
  }

  fn create(level: Arc<SessionSnapshot<SelectedLevel>>, host: Arc<XrayVfsHost>, audio: Option<LevelAudio>) -> Self {
    let DrawnSurfaces { materials, textures } = Self::find_surfaces(&level, &host);
    let resolver: TextureResolver = TextureResolver::new(
      level.roots.clone(),
      level.source.get_texture_scope(),
      textures.iter().map(convert_texture_reference),
    );

    Self {
      materials,
      level,
      host,
      textures: Arc::new(resolver),
      audio,
      has_ai_map: true,
      has_helpers: true,
      has_lamps: true,
      inputs: LevelInputs::new(),
    }
  }

  /// Leaves the level's AI map unread, for a view without the debug views that show it.
  pub fn without_ai_map(self) -> Self {
    Self {
      has_ai_map: false,
      ..self
    }
  }

  /// Leaves the helpers of the level's objects unread, for a view that never shows them.
  pub fn without_helpers(self) -> Self {
    Self {
      has_helpers: false,
      ..self
    }
  }

  /// Leaves out the lamps of the level's spawn, for a host whose own objects light it.
  pub fn without_lamps(self) -> Self {
    Self {
      has_lamps: false,
      ..self
    }
  }

  /// Returns the level's materials and textures from its parts, resolving any that were dropped.
  ///
  /// Without roots to search, each material has its base texture alone and no texture is found, which draws every
  /// surface flat.
  fn find_surfaces(level: &SessionSnapshot<SelectedLevel>, host: &XrayVfsHost) -> DrawnSurfaces {
    if let (Some(surfaces), Some(textures)) = (LevelSurfacesPart::find(level), LevelTexturesPart::find(level)) {
      return DrawnSurfaces {
        materials: Self::list_materials(level, &surfaces),
        textures,
      };
    }

    match host.search(&level.roots) {
      Ok(search) => DrawnSurfaces {
        materials: Self::list_materials(level, &LevelSurfacesPart::get(level, &search)),
        textures: LevelTexturesPart::get(level, &search),
      },
      Err(error) => {
        LevelPresentationReport::unresolved_surfaces(&level.source, &error);

        DrawnSurfaces {
          materials: Self::list_materials(level, &[]),
          textures: Arc::default(),
        }
      }
    }
  }

  fn list_materials(level: &SessionSnapshot<SelectedLevel>, surfaces: &[XraySurfaceDescriptor]) -> Arc<Vec<Material>> {
    Arc::new(LevelSurfacesPart::list_materials(&level.level, surfaces))
  }

  /// Returns a source drawing `next`, a later snapshot of the same level, that shares the resolved textures.
  ///
  /// Materials carry over until `next` holds its own surfaces.
  pub fn follow(&self, next: Arc<SessionSnapshot<SelectedLevel>>) -> Self {
    Self {
      materials: LevelSurfacesPart::find(&next).map_or_else(
        || Arc::clone(&self.materials),
        |surfaces| Self::list_materials(&next, &surfaces),
      ),
      level: next,
      host: Arc::clone(&self.host),
      textures: Arc::clone(&self.textures),
      audio: self.audio.clone(),
      has_ai_map: self.has_ai_map,
      has_helpers: self.has_helpers,
      has_lamps: self.has_lamps,
      inputs: LevelInputs::new(),
    }
  }

  /// Returns the drawn snapshot.
  pub fn get_level(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    &self.level
  }

  /// Returns whether both sources share one texture resolver.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn shares_textures_with(&self, other: &Self) -> bool {
    Arc::ptr_eq(&self.textures, &other.textures)
  }

  /// Returns a search over the level's roots.
  fn search(&self) -> XrfResult<XraySearch> {
    self.host.search(&self.level.roots)
  }

  /// Lists the session parts `read` depends on; reading any other part panics in a test.
  ///
  /// The pooled ones are built ahead of its loads, and a stale one reruns the read (`LevelRenderParts::select_reload`).
  pub(crate) fn list_dependencies(read: WorldLevelRead) -> &'static [SessionPartId] {
    match read {
      WorldLevelRead::Sectors => &const { [SessionPartId::of::<LevelGeometryPart>()] },
      WorldLevelRead::Lights => {
        &const {
          [
            SessionPartId::of::<LevelSectionsPart>(),
            SessionPartId::of::<LevelLightsPart>(),
          ]
        }
      }
      WorldLevelRead::Weather => {
        &const {
          [
            SessionPartId::of::<LevelEnvironmentPart>(),
            SessionPartId::of::<LevelWeatherPart>(),
            SessionPartId::of::<LevelSoundFilesPart>(),
          ]
        }
      }
      WorldLevelRead::Spawn => {
        &const {
          [
            SessionPartId::of::<LevelSpawnPart>(),
            SessionPartId::of::<LevelSectionsPart>(),
          ]
        }
      }
      // Sound emitters are placed among the level objects.
      WorldLevelRead::Helpers | WorldLevelRead::Sounds => {
        &const {
          [
            SessionPartId::of::<LevelSpawnPart>(),
            SessionPartId::of::<LevelGraphPart>(),
            SessionPartId::of::<LevelPlacementsPart>(),
            SessionPartId::of::<LevelSectionsPart>(),
            SessionPartId::of::<LevelSoundFilesPart>(),
          ]
        }
      }
      WorldLevelRead::Models | WorldLevelRead::Animations => &const { [SessionPartId::of::<LevelSpawnVisualsPart>()] },
      WorldLevelRead::Grass => &const { [SessionPartId::of::<LevelDetailsPart>()] },
      WorldLevelRead::AiMap => &const { [SessionPartId::of::<LevelAiMapPart>()] },
      WorldLevelRead::Particles => {
        &const {
          [
            SessionPartId::of::<LevelSectionsPart>(),
            SessionPartId::of::<LevelParticlesPart>(),
            SessionPartId::of::<LevelCollisionPart>(),
          ]
        }
      }
      WorldLevelRead::Zones => &const { [SessionPartId::of::<LevelSpawnPart>()] },
      WorldLevelRead::Hemi => &const { [SessionPartId::of::<LevelHemiPart>()] },
      WorldLevelRead::ObjectMotions => &const { [SessionPartId::of::<LevelObjectMotionsPart>()] },
    }
  }

  /// Runs `read` through `search`, limited to the parts `kind` depends on (`list_dependencies`).
  fn read_declared<T>(&self, kind: WorldLevelRead, search: &XraySearch, read: impl FnOnce(&XraySearch) -> T) -> T {
    self
      .level
      .parts
      .read_declared(kind.get_name(), Self::list_dependencies(kind), search, read)
  }

  /// Runs `read` through a new search, limited to the parts `kind` depends on (`list_dependencies`).
  fn read_as<T>(&self, kind: WorldLevelRead, read: impl FnOnce(&XraySearch) -> XrfResult<T>) -> XrfResult<T> {
    self.read_declared(kind, &self.search()?, read)
  }

  /// Launches the builds a read of `parts` waits for, each after the builds of its own dependencies.
  ///
  /// Nothing is built when the roots cannot be searched; the loads that read the part report the failure.
  fn launch_parts(&self, workers: &LoadWorkers, parts: &[SessionPartId]) -> Vec<LoadNode<()>> {
    LevelInputBuild::list_for(parts)
      .into_iter()
      .map(|build| {
        let inputs: Vec<LoadNode<()>> = self.launch_parts(workers, build.part.get_dependencies());
        let (level, host) = (Arc::clone(&self.level), Arc::clone(&self.host));

        self
          .inputs
          .launch(workers, &self.level.parts, build.part, &[&inputs], move || {
            if let Ok(search) = host.search(&level.roots) {
              (build.build)(&level, &search);
            }
          })
      })
      .collect()
  }

  /// Reads the sections the level's spawned objects name; `None` when spawn or configs are unreadable.
  fn read_sections(level: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Option<Arc<Ltx>> {
    LevelSectionsPart::get(level, search)
      .inspect_err(LevelPresentationReport::missing_sections)
      .ok()
  }
}

impl RenderAssetSource for LevelRenderSource {
  fn get_texture_scope(&self, reference: &str) -> &str {
    self.textures.get_texture_scope(&self.host, reference)
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read(&self.host, reference)
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<RenderTextureSequence>> {
    self.textures.read_sequence(&self.host, reference)
  }

  fn is_texture_sequence(&self, reference: &str) -> bool {
    self.textures.is_sequence(&self.host, reference)
  }

  fn forget_textures(&self, names: &[String]) {
    self.textures.forget(names);
  }

  fn get_texture_stamp(&self, reference: &str) -> Option<u64> {
    self.textures.get_stamp(&self.host, reference)
  }
}

impl RenderLevelSource for LevelRenderSource {
  fn get_sector_count(&self) -> u32 {
    self.level.get_sectors().len() as u32
  }

  fn get_materials(&self) -> &[Material] {
    &self.materials
  }
}

impl WorldLevelSource for LevelRenderSource {
  fn get_engine(&self) -> XrayEngine {
    self.level.engine.engine
  }

  /// Returns the session's scene key; reopening the level gives a new one and restreams the scene.
  fn get_scene_key(&self) -> Option<String> {
    Some(LevelRenderParts::format_scene_key(self.level.session_id))
  }

  /// Launches the builds of the pooled parts `read` depends on, as inputs of its loads.
  fn launch_inputs(&self, workers: &LoadWorkers, read: WorldLevelRead) -> Vec<LoadNode<()>> {
    self.launch_parts(workers, Self::list_dependencies(read))
  }

  fn pack_sector(&self, sector: u32) -> XrfResult<WorldSector> {
    let sectors: &[LevelSector] = self.level.get_sectors();
    let root: u32 = sectors
      .get(sector as usize)
      .ok_or_else(|| XrfError::not_found(format!("The level has no sector {sector}")))?
      .root;
    let composition: LevelSectorComposition = LevelSectorComposition::of(&self.level.visuals, root);
    let geometry: Arc<LevelGeomSource<InMemoryChunkDataSource>> = self.read_as(WorldLevelRead::Sectors, |search| {
      LevelGeometryPart::get(&self.level, search)
    })?;
    let imported: ImportedSector =
      XraySectorImport::new(&self.level.visuals, self.level.level.shaders.as_ref(), &geometry)
        .import(sector, &composition);

    LevelPresentationReport::imported_sector(&imported);

    Ok(WorldSector {
      sector: imported.sector,
      skipped: imported.skipped,
    })
  }

  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<StaticSectorSize>>> {
    let visuals: &LevelVisualsChunk = &self.level.visuals;

    Ok(Some(
      self
        .level
        .get_sectors()
        .iter()
        .map(|sector| XraySectorSize::measure(visuals, &LevelSectorComposition::of(visuals, sector.root)))
        .collect(),
    ))
  }

  /// Releases the level's geometry, which only sector packing reads.
  fn finish_packing(&self) {
    LevelGeometryPart::release(&self.level);
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let packed: PackedLevelLights = self.read_as(WorldLevelRead::Lights, |search| {
      Ok(LevelLightsPart::pack(
        level,
        search,
        Self::read_sections(level, search).as_deref(),
        self.has_lamps,
      ))
    })?;

    self
      .textures
      .extend(packed.projectors.iter().map(convert_texture_reference));

    Ok(packed.lights)
  }

  fn read_object_lights(&self, lights: &[WorldObjectLight]) -> XrfResult<Vec<Vec<LightDescription>>> {
    let packed: PackedObjectLights = self.read_as(WorldLevelRead::Lights, |search| {
      Ok(LevelLightsPart::pack_object_lights(
        &self.level,
        search,
        lights.iter().map(|it| (&*it.light, it.visual.as_deref())),
      ))
    })?;

    self
      .textures
      .extend(packed.projectors.iter().map(convert_texture_reference));

    Ok(packed.lights)
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;

    self.read_as(WorldLevelRead::Weather, |search| {
      let environment: Arc<LevelEnvironment> = LevelEnvironmentPart::get(level, search)?;

      // Sound files are recorded in their own part, so the weather part records only weather files.
      Ok(LevelSoundFilesPart::with_files(level, search, |files| {
        LevelWeatherPart::record(level, search, |search| {
          LevelWorldWeather::read(level, &environment, search, files)
        })
      }))
    })
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    let environment: Arc<LevelEnvironment> = self.read_as(WorldLevelRead::Weather, |search| {
      LevelEnvironmentPart::get(&self.level, search)
    })?;
    let cycle = environment
      .catalog
      .find_cycle(name)
      .ok_or_else(|| XrfError::not_found(format!("There is no weather cycle '{name}'")))?;

    Ok(cycle.list_descriptors(environment.catalog.engine))
  }

  fn read_grass(&self) -> XrfResult<Option<RenderLevelGrass>> {
    let inputs: Option<LevelDetailsInputs> = self.read_as(WorldLevelRead::Grass, |search| {
      LevelDetailsPart::read(&self.level, search)
    })?;
    let Some(inputs) = inputs else {
      return Ok(None);
    };
    let is_passable = |material: u16| inputs.passable_materials.contains(&material);

    self
      .textures
      .extend(inputs.textures.iter().map(convert_texture_reference));

    Ok(Some(
      XrayGrassImport::new(
        &inputs.details,
        &inputs.cutoffs,
        &inputs.collision.geometry,
        &is_passable,
      )
      .import(),
    ))
  }

  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    if !self.has_ai_map {
      return Ok(None);
    }

    self.read_as(WorldLevelRead::AiMap, |search| {
      LevelAiMapPart::read(&self.level, search)
    })
  }

  fn read_spawn(&self) -> XrfResult<WorldLevelSpawn> {
    self.read_as(WorldLevelRead::Spawn, |search| {
      let spawn = LevelSpawnPart::get(&self.level, search)?;

      Ok(LevelSpawnRender::get(
        &spawn,
        Self::read_sections(&self.level, search).as_deref(),
      ))
    })
  }

  /// Reads the level object helpers, sound emitter spheres included.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    if !self.has_helpers {
      return Ok(RenderLevelHelpers::default());
    }

    self.read_as(WorldLevelRead::Helpers, |search| {
      // Each helper takes its object's index in this listing as its id.
      let objects: LevelObjectsDescription = LevelObjectsDescription::read(&self.level, search)?;
      let emitters: LevelSoundEmitters = LevelSoundFilesPart::with_files(&self.level, search, |files| {
        LevelSoundEmitters::read(&self.level, search, Some(&objects), files)
      });
      let mut helpers: RenderLevelHelpers = RenderLevelHelpers::from(&objects);

      helpers.objects.extend(emitters.to_helpers());

      Ok(helpers)
    })
  }

  fn read_particles(&self) -> XrfResult<Option<WorldLevelParticles>> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let (packed, collision) = self.read_as(WorldLevelRead::Particles, |search| {
      let packed: PackedLevelParticles =
        LevelParticlesPart::pack(level, search, Self::read_sections(level, search).as_deref())?;

      Ok((packed, LevelCollisionPart::get(level, search)))
    })?;

    self
      .textures
      .extend(packed.textures.iter().map(convert_texture_reference));

    Ok(Some(WorldLevelParticles {
      library: packed.library,
      profile: ParticleEngineProfile::new(level.engine.engine, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT),
      placements: packed.placements,
      sprites: packed.sprites,
      collider: collision
        .inspect_err(|error| LevelPresentationReport::missing_particle_collision(&level.source, error))
        .ok()
        .map(|collision| {
          Box::new(LevelParticleCollider::new(Arc::clone(&collision.tracer))) as Box<dyn ParticleCollider>
        }),
    }))
  }

  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    let spawn = self.read_as(WorldLevelRead::Zones, |search| LevelSpawnPart::get(&self.level, search))?;

    Ok(WorldLevelZones {
      engine: self.level.engine.engine,
      zones: LevelSpawnZones::list(&spawn),
    })
  }

  /// Returns the level's hemi estimator; the part that builds it logs a failure.
  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    let search: XraySearch = self
      .search()
      .inspect_err(|error| log::warn!("The level's hemi estimator cannot be read: {error}"))
      .ok()?;

    self.read_declared(WorldLevelRead::Hemi, &search, |search| {
      LevelHemiPart::get(&self.level, search).ok()
    })
  }

  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    self.read_as(WorldLevelRead::ObjectMotions, |search| {
      LevelObjectMotionsPart::read(&self.level, search, name)
    })
  }

  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    if self.audio.is_none() {
      return Ok(WorldLevelSounds::default());
    }

    self.read_as(WorldLevelRead::Sounds, |search| {
      LevelWorldSounds::read(&self.level, search)
    })
  }

  fn read_sound(&self, reference: &str) -> WorldSound {
    match self.search() {
      Ok(search) => self.read_declared(WorldLevelRead::Sounds, &search, |search| {
        LevelSoundFilesPart::with_files(&self.level, search, |files| files.get(reference))
      }),
      Err(error) => {
        log::warn!("The sound '{reference}' cannot be read: {error}");

        WorldSound::new(reference, None)
      }
    }
  }

  /// Opens a sound scene on the audio control thread, with sounds from the level's roots and walls from its collision
  /// form; `None` for a silent source.
  fn open_sound(&self, workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    let audio: &LevelAudio = self.audio.as_ref()?;
    let assets: Arc<dyn AudioAssetSource> = Arc::new(LevelSoundAssets::new(
      Arc::clone(&self.host),
      self.level.roots.clone(),
      self.textures.get_shared_key().to_owned(),
    ));
    let geometry: Arc<dyn AudioSceneGeometry> = Arc::new(LevelSoundGeometry::new(
      Arc::clone(&self.level),
      Arc::clone(&self.host),
      workers.clone(),
    ));
    let producer: AudioSceneProducer = audio
      .server
      .open_scene(Arc::clone(&assets), Some(Arc::clone(&geometry)))
      .inspect_err(|error| log::warn!("The level's sound cannot play: {error}"))
      .ok()?;

    Some(Box::new(LevelSoundSink::new(
      producer,
      audio.sequences.clone(),
      assets,
      geometry,
    )))
  }

  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<WorldSpawnModels> {
    self.read_models(names, SpawnModelPose::Baked(pose))
  }

  fn read_skinned_models(&self, names: &[String]) -> XrfResult<WorldSpawnModels> {
    self.read_models(names, SpawnModelPose::Skinned)
  }

  fn read_animations(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self
      .read_as(WorldLevelRead::Animations, |search| {
        LevelSpawnVisualsPart::with_reader(&self.level, search, |visuals| visuals.read_skeleton(visual))
      })
      .map(Arc::new)
  }

  fn read_visual_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    self.read_as(WorldLevelRead::Models, |search| {
      LevelSpawnVisualsPart::with_reader(&self.level, search, |visuals| visuals.read_bounds(visual))
    })
  }
}

impl LevelRenderSource {
  /// Reads a batch of spawned visuals, baked or skinned as `pose` says.
  fn read_models(&self, names: &[String], pose: SpawnModelPose<'_>) -> XrfResult<WorldSpawnModels> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let search: XraySearch = self.search()?;
    let mut failures: Vec<RenderLoadFailure> = Vec::new();
    // A visual that cannot be read is left out and returned among the failures.
    let read: Vec<NamedSpawnVisual<'_>> = self.read_declared(WorldLevelRead::Models, &search, |search| {
      LevelSpawnVisualsPart::with_reader(level, search, |visuals| {
        names
          .iter()
          .filter_map(|name| {
            match pose
              .get_cycle()
              .map_or_else(|| visuals.get(name), |cycle| visuals.get_posed(name, cycle))
            {
              Ok(visual) => {
                // A refused model is among the failures too, though a placeholder is drawn for it.
                failures.extend(visual.refusal.as_ref().map(|error| RenderLoadFailure {
                  name: name.clone(),
                  reason: error.to_string(),
                }));

                Some(NamedSpawnVisual {
                  name: name.as_str(),
                  visual,
                })
              }
              Err(error) => {
                failures.push(RenderLoadFailure {
                  name: name.clone(),
                  reason: error.to_string(),
                });

                None
              }
            }
          })
          .collect()
      })
    });

    self.textures.extend(
      read
        .iter()
        .flat_map(|NamedSpawnVisual { visual, .. }| visual.textures.iter().map(convert_texture_reference)),
    );

    Ok(WorldSpawnModels {
      models: read
        .iter()
        .map(|NamedSpawnVisual { name, visual }| {
          let skeleton: Option<WorldModelSkeleton> = pose
            .is_skinned()
            .then(|| WorldModelSkeleton::of(&visual.package.description))
            .flatten();

          WorldSpawnModel {
            name: (*name).to_owned(),
            // The world poses a skinned package; one without a skeleton is baked into its rest pose.
            package: if skeleton.is_some() {
              visual.package.clone()
            } else {
              VisualPoser::pose(&visual.package, visual.rest.as_deref())
            },
            materials: visual.list_materials(),
            skeleton,
          }
        })
        .collect(),
      failures,
    })
  }
}

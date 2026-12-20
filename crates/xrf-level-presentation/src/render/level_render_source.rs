use std::sync::Arc;

use xrf_anm::AnmFile;
use xrf_audio::{AudioAssetSource, AudioSceneGeometry, AudioSceneProducer};
use xrf_chunk::InMemoryChunkDataSource;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_level::{LevelGeomSource, LevelSector, LevelSectorComposition, LevelVisualsChunk};
use xrf_level_source::{
  LevelCollisionPart, LevelDetailsPart, LevelEnvironment, LevelEnvironmentPart, LevelGeometryPart, LevelLightsPart,
  LevelObjectMotionsPart, LevelSectionsPart, LevelSpawnPart, LevelSpawnVisualsPart, LevelSurfacesPart,
  LevelTextureReference, LevelTexturesPart, LevelWeatherPart, PackedLevelDetails, PackedLevelLights, SelectedLevel,
};
use xrf_ltx::Ltx;
use xrf_material::{XrayReducedTextures, XraySurfaceDescriptor};
use xrf_math::Aabb;
use xrf_particles::{ParticleCollider, ParticleEngineProfile};
use xrf_renderer_contract::{
  LoadNode, LoadPrerequisite, RenderAssetSource, RenderLevelAiMap, RenderLevelDetails, RenderLevelHelpers,
  RenderLevelParticles, RenderLevelSource, RenderLevelSpawn, RenderLoadFailure, RenderModelSkeleton, RenderSpawnModel,
  RenderSpawnModels, RenderWorkers,
};
use xrf_renderer_host::TextureResolver;
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::{XraySearch, XrayVfsHost};
use xrf_visual::{
  AnimatedSkeleton, HemiEstimator, LightsDescription, SectorAttributes, SectorPackage, SectorPacker, SectorSize,
  VisualPackage, VisualPoser,
};
use xrf_world::{
  WorldLevelRead, WorldLevelSounds, WorldLevelSource, WorldLevelWeather, WorldLevelZones, WorldSound, WorldSoundSink,
};

use crate::objects::LevelObjectsDescription;
use crate::parts::{LevelAiMapPart, LevelHemiPart, LevelParticlesPart, NamedSpawnVisual, PackedLevelParticles};
use crate::render::level_inputs::LevelInputs;
use crate::render::spawn_model_pose::SpawnModelPose;
use crate::render::{LevelAudio, LevelParticleCollider, LevelRenderParts, convert_texture_reference};
use crate::report::LevelPresentationReport;
use crate::sound::{
  LevelSoundAssets, LevelSoundEmitters, LevelSoundFilesPart, LevelSoundGeometry, LevelSoundSink, LevelWorldSounds,
};
use crate::spawn::{LevelSpawnRender, LevelSpawnZones};
use crate::weather::LevelWorldWeather;

/// Drawn shader table and the textures its surfaces bind.
struct DrawnSurfaces {
  surfaces: Arc<Vec<XraySurfaceDescriptor>>,
  textures: Arc<Vec<LevelTextureReference>>,
}

/// Open level for the world and native renderer: sectors packed on loader request, textures read from the open's roots.
/// `LevelRenderParts` maps its session parts to the scene.
pub struct LevelRenderSource {
  level: Arc<SessionSnapshot<SelectedLevel>>,
  host: Arc<XrayVfsHost>,
  /// Shader table surfaces of the drawn snapshot.
  surfaces: Arc<Vec<XraySurfaceDescriptor>>,
  /// Texture resolutions: surface textures at open, light projectors once read, others on request. Shared by the
  /// session's later sources.
  textures: Arc<TextureResolver>,
  /// Textures the game loads one step coarser, from the sections read at open.
  reduced: XrayReducedTextures,
  audio: LevelAudio,
  /// The snapshot's parts built as its loads' inputs.
  inputs: LevelInputs,
}

impl LevelRenderSource {
  /// Vertex attributes a level surface is drawn with, including the tangent frame, whose fourth bytes hold the base
  /// coordinate's low bytes, and water's vertex colour.
  const DRAWN_ATTRIBUTES: SectorAttributes = SectorAttributes {
    binormals: true,
    colors: true,
    lightmap_uvs: true,
    normals: true,
    tangents: true,
    uvs: true,
  };

  /// Creates a source drawing `level` with its parts' surfaces and textures, playing sound through `audio`.
  pub fn new(level: Arc<SessionSnapshot<SelectedLevel>>, host: Arc<XrayVfsHost>, audio: LevelAudio) -> Self {
    let DrawnSurfaces { surfaces, textures } = Self::find_surfaces(&level, &host);
    let resolver: TextureResolver = TextureResolver::new(
      level.roots.clone(),
      level.source.get_texture_scope(),
      textures.iter().map(convert_texture_reference),
    );

    Self {
      reduced: Self::find_reduced(&level).unwrap_or_default(),
      surfaces,
      level,
      host,
      textures: Arc::new(resolver),
      audio,
      inputs: LevelInputs::new(),
    }
  }

  /// Returns the level's surfaces and textures from its parts, resolving any a commit dropped; empty when the roots
  /// cannot be searched, which draws surfaces flat.
  fn find_surfaces(level: &SessionSnapshot<SelectedLevel>, host: &XrayVfsHost) -> DrawnSurfaces {
    if let (Some(surfaces), Some(textures)) = (LevelSurfacesPart::find(level), LevelTexturesPart::find(level)) {
      return DrawnSurfaces { surfaces, textures };
    }

    match host.search(&level.roots) {
      Ok(search) => DrawnSurfaces {
        surfaces: LevelSurfacesPart::get(level, &search),
        textures: LevelTexturesPart::get(level, &search),
      },
      Err(error) => {
        LevelPresentationReport::unresolved_surfaces(&level.source, &error);

        DrawnSurfaces {
          surfaces: Arc::default(),
          textures: Arc::default(),
        }
      }
    }
  }

  /// Returns the reduced textures from already-held sections, so texture loads never wait on configs.
  fn find_reduced(level: &SessionSnapshot<SelectedLevel>) -> Option<XrayReducedTextures> {
    LevelSectionsPart::find(level)
      .as_ref()
      .and_then(|sections| sections.section(XrayReducedTextures::SECTION))
      .map(|section| XrayReducedTextures::new(section.iter().map(|(key, _)| key)))
  }

  /// Returns a source drawing `next`, a later snapshot sharing value and surfaces, keeping resolved and reduced
  /// textures until `next` has its own sections.
  pub fn follow(&self, next: Arc<SessionSnapshot<SelectedLevel>>) -> Self {
    Self {
      reduced: Self::find_reduced(&next).unwrap_or_else(|| self.reduced.clone()),
      surfaces: LevelSurfacesPart::find(&next).unwrap_or_else(|| Arc::clone(&self.surfaces)),
      level: next,
      host: Arc::clone(&self.host),
      textures: Arc::clone(&self.textures),
      audio: self.audio.clone(),
      inputs: LevelInputs::new(),
    }
  }

  /// Returns the drawn snapshot.
  pub fn get_level(&self) -> &Arc<SessionSnapshot<SelectedLevel>> {
    &self.level
  }

  /// Returns whether it shares `other`'s texture resolver, as a following source does.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn shares_textures_with(&self, other: &Self) -> bool {
    Arc::ptr_eq(&self.textures, &other.textures)
  }

  /// Returns a search over the open's roots for renderer reads.
  fn search(&self) -> XrfResult<XraySearch> {
    self.host.search(&self.level.roots)
  }

  /// Launches the build of part `K` by `build` as a load's input once `inputs` settled; where the roots cannot be
  /// searched it builds nothing, leaving the failure to the loads that read the part.
  fn launch_part<K: SessionPart>(
    &self,
    workers: &RenderWorkers,
    inputs: &[&dyn LoadPrerequisite],
    build: fn(&SessionSnapshot<SelectedLevel>, &XraySearch),
  ) -> LoadNode<()> {
    let (level, host) = (Arc::clone(&self.level), Arc::clone(&self.host));

    self.inputs.launch::<K>(workers, &self.level.parts, inputs, move || {
      if let Ok(search) = host.search(&level.roots) {
        build(&level, &search);
      }
    })
  }

  fn launch_spawn(&self, workers: &RenderWorkers) -> LoadNode<()> {
    self.launch_part::<LevelSpawnPart>(workers, &[], |level, search| {
      let _ = LevelSpawnPart::get(level, search);
    })
  }

  fn launch_sections(&self, workers: &RenderWorkers) -> LoadNode<()> {
    let spawn: LoadNode<()> = self.launch_spawn(workers);

    self.launch_part::<LevelSectionsPart>(workers, &[&spawn], |level, search| {
      let _ = LevelSectionsPart::get(level, search);
    })
  }

  fn launch_spawn_visuals(&self, workers: &RenderWorkers) -> LoadNode<()> {
    self.launch_part::<LevelSpawnVisualsPart>(workers, &[], |level, search| {
      LevelSpawnVisualsPart::with_reader(level, search, |_| ());
    })
  }

  fn launch_environment(&self, workers: &RenderWorkers) -> LoadNode<()> {
    self.launch_part::<LevelEnvironmentPart>(workers, &[], |level, search| {
      let _ = LevelEnvironmentPart::get(level, search);
    })
  }

  fn launch_collision(&self, workers: &RenderWorkers) -> LoadNode<()> {
    self.launch_part::<LevelCollisionPart>(workers, &[], |level, search| {
      let _ = LevelCollisionPart::get(level, search);
    })
  }

  fn launch_hemi(&self, workers: &RenderWorkers) -> LoadNode<()> {
    let collision: LoadNode<()> = self.launch_collision(workers);

    self.launch_part::<LevelHemiPart>(workers, &[&collision], |level, search| {
      let _ = LevelHemiPart::get(level, search);
    })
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
    self.textures.get_texture_scope(reference)
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read(&self.host, reference)
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    self.textures.read_sequence(&self.host, reference)
  }

  fn forget_textures(&self, names: &[String]) {
    self.textures.forget(names);
  }

  fn get_texture_stamp(&self, reference: &str) -> Option<u64> {
    self.textures.get_stamp(&self.host, reference)
  }

  fn is_texture_reduced(&self, reference: &str) -> bool {
    self.reduced.is_reduced(reference)
  }
}

impl RenderLevelSource for LevelRenderSource {
  fn get_sector_count(&self) -> u32 {
    self.level.get_sectors().len() as u32
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &self.surfaces
  }
}

impl WorldLevelSource for LevelRenderSource {
  /// Returns the session scene key: all sources of one opening share a scene, and reopening restreams it.
  fn get_scene_key(&self) -> Option<String> {
    Some(LevelRenderParts::format_scene_key(self.level.session_id))
  }

  /// The parts several loads, or the jobs of one, read: the geometry every sector packs from, the spawn and what it
  /// names, its visuals, the environment, the collision form and the hemi estimator built on it.
  fn launch_inputs(&self, workers: &RenderWorkers, read: WorldLevelRead) -> Vec<LoadNode<()>> {
    match read {
      WorldLevelRead::Sectors => vec![self.launch_part::<LevelGeometryPart>(workers, &[], |level, search| {
        let _ = LevelGeometryPart::get(level, search);
      })],
      WorldLevelRead::Spawn | WorldLevelRead::Zones => vec![self.launch_spawn(workers)],
      WorldLevelRead::Models | WorldLevelRead::Animations => vec![self.launch_spawn_visuals(workers)],
      WorldLevelRead::Lights => vec![self.launch_sections(workers), self.launch_spawn_visuals(workers)],
      WorldLevelRead::Particles => vec![
        self.launch_sections(workers),
        self.launch_spawn_visuals(workers),
        self.launch_environment(workers),
        self.launch_collision(workers),
      ],
      WorldLevelRead::Hemi => vec![self.launch_hemi(workers)],
      WorldLevelRead::Weather => vec![self.launch_environment(workers)],
      WorldLevelRead::Helpers
      | WorldLevelRead::Details
      | WorldLevelRead::AiMap
      | WorldLevelRead::ObjectMotions
      | WorldLevelRead::Sounds => Vec::new(),
    }
  }

  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    let sectors: &[LevelSector] = self.level.get_sectors();
    let root: u32 = sectors
      .get(sector as usize)
      .ok_or_else(|| XrfError::not_found(format!("The level has no sector {sector}")))?
      .root;
    let composition: LevelSectorComposition = LevelSectorComposition::of(&self.level.visuals, root);
    let geometry: Arc<LevelGeomSource<InMemoryChunkDataSource>> = LevelGeometryPart::get(&self.level, &self.search()?)?;
    let package: SectorPackage = SectorPacker::new(&self.level.visuals, self.level.level.shaders.as_ref(), &geometry)
      .pack(sector, &composition, Self::DRAWN_ATTRIBUTES);

    LevelPresentationReport::packed_sector(&package);

    Ok(package)
  }

  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<SectorSize>>> {
    let visuals: &LevelVisualsChunk = &self.level.visuals;

    Ok(Some(
      self
        .level
        .get_sectors()
        .iter()
        .map(|sector| SectorSize::of(visuals, &LevelSectorComposition::of(visuals, sector.root)))
        .collect(),
    ))
  }

  /// Releases the level's geometry, which only sectors are packed from.
  fn finish_packing(&self) {
    LevelGeometryPart::release(&self.level);
  }

  fn read_lights(&self) -> XrfResult<LightsDescription> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let search: XraySearch = self.search()?;
    let packed: PackedLevelLights =
      LevelLightsPart::pack(level, &search, Self::read_sections(level, &search).as_deref());

    self
      .textures
      .extend(packed.projectors.iter().map(convert_texture_reference));

    Ok(packed.lights)
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let search: XraySearch = self.search()?;
    let environment: Arc<LevelEnvironment> = LevelEnvironmentPart::get(level, &search)?;

    Ok(LevelWeatherPart::record(level, &search, |search| {
      LevelWorldWeather::read(level, &environment, search)
    }))
  }

  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    let environment: Arc<LevelEnvironment> = LevelEnvironmentPart::get(&self.level, &self.search()?)?;
    let cycle = environment
      .catalog
      .find_cycle(name)
      .ok_or_else(|| XrfError::not_found(format!("There is no weather cycle '{name}'")))?;

    Ok(cycle.list_descriptors(environment.catalog.engine))
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    let packed: Option<PackedLevelDetails> = LevelDetailsPart::pack(&self.level, &self.search()?)?;
    let Some(packed) = packed else {
      return Ok(None);
    };

    self
      .textures
      .extend(packed.textures.iter().map(convert_texture_reference));

    Ok(Some(RenderLevelDetails {
      package: packed.package,
      surfaces: packed.surfaces,
    }))
  }

  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    LevelAiMapPart::read(&self.level, &self.search()?)
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    let search: XraySearch = self.search()?;
    let spawn = LevelSpawnPart::get(&self.level, &search)?;

    Ok(LevelSpawnRender::get(
      &spawn,
      Self::read_sections(&self.level, &search).as_deref(),
    ))
  }

  /// Reads the level object helpers, sound emitter spheres included.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    let search: XraySearch = self.search()?;
    // The objects the page lists, in its order: each helper is named by its object's place among them.
    let objects: LevelObjectsDescription = LevelObjectsDescription::read(&self.level, &search)?;
    let emitters: LevelSoundEmitters = LevelSoundFilesPart::with_files(&self.level, &search, |files| {
      LevelSoundEmitters::read(&self.level, &search, Some(&objects), files)
    });
    let mut helpers: RenderLevelHelpers = RenderLevelHelpers::from(&objects);

    helpers.objects.extend(emitters.to_helpers());

    Ok(helpers)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let search: XraySearch = self.search()?;
    let packed: PackedLevelParticles =
      LevelParticlesPart::pack(level, &search, Self::read_sections(level, &search).as_deref())?;
    let collision = LevelCollisionPart::get(level, &search);

    self
      .textures
      .extend(packed.textures.iter().map(convert_texture_reference));

    Ok(Some(RenderLevelParticles {
      library: Arc::new(packed.library),
      profile: ParticleEngineProfile::new(level.engine.engine, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT),
      placements: packed.placements,
      surfaces: packed.surfaces,
      collider: collision
        .inspect_err(|error| LevelPresentationReport::missing_particle_collision(&level.source, error))
        .ok()
        .map(|collision| {
          Arc::new(LevelParticleCollider::new(Arc::clone(&collision.tracer))) as Arc<dyn ParticleCollider>
        }),
    }))
  }

  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    let spawn = LevelSpawnPart::get(&self.level, &self.search()?)?;

    Ok(WorldLevelZones {
      engine: self.level.engine.engine,
      zones: LevelSpawnZones::list(&spawn),
    })
  }

  /// Returns the level's hemi estimator; failures are reported where it is built.
  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    let search: XraySearch = self
      .search()
      .inspect_err(|error| log::warn!("The level's hemi estimator cannot be read: {error}"))
      .ok()?;

    LevelHemiPart::get(&self.level, &search).ok()
  }

  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    LevelObjectMotionsPart::read(&self.level, &self.search()?, name)
  }

  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    LevelWorldSounds::read(&self.level, &self.search()?)
  }

  fn read_sound(&self, reference: &str) -> WorldSound {
    match self.search() {
      Ok(search) => LevelSoundFilesPart::with_files(&self.level, &search, |files| files.get(reference)),
      Err(error) => {
        log::warn!("The sound '{reference}' cannot be read: {error}");

        WorldSound::new(reference, None)
      }
    }
  }

  /// Opens a sound scene on the audio control thread, reading sounds from the open's roots and shaped by the collision
  /// form.
  fn open_sound(&self, workers: &RenderWorkers) -> Option<Box<dyn WorldSoundSink>> {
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
    let producer: AudioSceneProducer = self
      .audio
      .server
      .open_scene(Arc::clone(&assets), Some(Arc::clone(&geometry)))
      .inspect_err(|error| log::warn!("The level's sound cannot play: {error}"))
      .ok()?;

    Some(Box::new(LevelSoundSink::new(
      producer,
      self.audio.sequences.clone(),
      assets,
      geometry,
    )))
  }

  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<RenderSpawnModels> {
    self.read_models(names, SpawnModelPose::Baked(pose))
  }

  fn read_skinned_models(&self, names: &[String]) -> XrfResult<RenderSpawnModels> {
    self.read_models(names, SpawnModelPose::Skinned)
  }

  fn read_animations(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    let search: XraySearch = self.search()?;

    LevelSpawnVisualsPart::with_reader(&self.level, &search, |visuals| visuals.read_skeleton(visual)).map(Arc::new)
  }

  fn read_visual_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    let search: XraySearch = self.search()?;

    LevelSpawnVisualsPart::with_reader(&self.level, &search, |visuals| visuals.read_bounds(visual))
  }
}

impl LevelRenderSource {
  /// Reads a batch of spawned visuals standing as `pose` says.
  fn read_models(&self, names: &[String], pose: SpawnModelPose<'_>) -> XrfResult<RenderSpawnModels> {
    let level: &SessionSnapshot<SelectedLevel> = &self.level;
    let search: XraySearch = self.search()?;
    let mut failures: Vec<RenderLoadFailure> = Vec::new();
    // A visual that cannot be read is reported by the reader, and left out.
    let read: Vec<NamedSpawnVisual<'_>> = LevelSpawnVisualsPart::with_reader(level, &search, |visuals| {
      names
        .iter()
        .filter_map(|name| {
          match pose
            .get_cycle()
            .map_or_else(|| visuals.get(name), |cycle| visuals.get_posed(name, cycle))
          {
            Ok(visual) => Some(NamedSpawnVisual {
              name: name.as_str(),
              visual,
            }),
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
    });

    self.textures.extend(
      read
        .iter()
        .flat_map(|NamedSpawnVisual { visual, .. }| visual.textures.iter().map(convert_texture_reference)),
    );

    Ok(RenderSpawnModels {
      models: read
        .iter()
        .map(|NamedSpawnVisual { name, visual }| {
          let skeleton: Option<RenderModelSkeleton> = pose
            .is_skinned()
            .then(|| RenderModelSkeleton::of_visual(&visual.package.description))
            .flatten();

          RenderSpawnModel {
            name: (*name).to_owned(),
            // Its skin kept where the renderer poses it, and baked into its rest pose where it does not.
            package: if skeleton.is_some() {
              VisualPackage {
                description: visual.package.description.clone(),
                buffer: visual.package.buffer.clone(),
              }
            } else {
              VisualPoser::pose(&visual.package, visual.rest.as_deref())
            },
            surfaces: visual.surfaces.clone(),
            skeleton,
          }
        })
        .collect(),
      failures,
    })
  }
}

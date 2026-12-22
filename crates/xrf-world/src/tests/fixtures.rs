use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_anm::AnmFile;
use xrf_collections::HashMap;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_material::XraySurfaceDescriptor;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelAiMap, RenderLevelDetails, RenderLevelHelpers, RenderLevelParticles, RenderLevelSource,
  RenderLevelSpawn, RenderLoadFailure, RenderSky, RenderSkyTextures, RenderSpawnModel, RenderSpawnModels,
  StaticObjectHemisphere, WeatherTextureKind,
};
use xrf_streaming::{LoadNode, LoadWorkers};
use xrf_visual::{
  AnimatedSkeleton, HemiEstimator, LightsDescription, SectorPackage, SectorSize, VisualBounds, VisualDescription,
  VisualPackage,
};

use crate::contract::world_viewport_event::WorldViewportEvent;
use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_event_sink::WorldEventSink;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_view_provider::WorldViewProvider;
use crate::host::zone::world_level_zones::WorldLevelZones;

/// How a test level packs a sector.
pub(crate) type TestSectorPack = Box<dyn Fn(u32) -> XrfResult<SectorPackage> + Send + Sync>;

/// How many times each read of a test level, or of the sources sharing its count, was asked for.
#[derive(Default)]
pub(crate) struct TestLevelReads {
  pub lights: AtomicU32,
  pub weather: AtomicU32,
  pub spawn: AtomicU32,
  pub particles: AtomicU32,
  pub details: AtomicU32,
  /// Batches of models, which its spawn's visuals are read in.
  pub models: AtomicU32,
}

impl TestLevelReads {
  /// The lights, weather, spawn, particles and grass reads asked for so far.
  pub(crate) fn count(&self) -> [u32; 5] {
    [&self.lights, &self.weather, &self.spawn, &self.particles, &self.details].map(|count| count.load(Ordering::SeqCst))
  }
}

/// A level holding only what a test gives it; anything else it is asked for is not found, each ask counted in `reads`.
pub(crate) struct TestLevelSource {
  pub key: Option<String>,
  pub sectors: u32,
  pub pack: TestSectorPack,
  /// Called as a load's packing finishes; nothing by default.
  pub finish_packing: Box<dyn Fn() + Send + Sync>,
  /// The sectors' size it answers, none by default.
  pub size: Option<Vec<SectorSize>>,
  pub motions: HashMap<String, AnmFile>,
  pub sounds: WorldLevelSounds,
  pub zones: WorldLevelZones,
  /// The sink the scene's sound frames go to, taken by the first scene asking.
  pub sound_sink: Mutex<Option<Box<dyn WorldSoundSink>>>,
  pub reads: Arc<TestLevelReads>,
  /// How long reading its helpers takes, standing for a slow worker on a loaded machine.
  pub helpers_delay: Duration,
  /// How long reading its AI map takes, likewise.
  pub ai_map_delay: Duration,
  /// The camera's hemi estimator it answers, none by default.
  pub hemi: Option<Arc<HemiEstimator>>,
  /// The lighting objects stand in without an estimator, none by default.
  pub fallback: Option<StaticObjectHemisphere>,
  /// Spawn to return; `None` by default.
  pub spawn: Option<RenderLevelSpawn>,
  /// Visuals it reads as empty models, every other one failing; none by default.
  pub visuals: Vec<String>,
  /// What its visuals play motions on, by name, every other one failing; none by default.
  pub skeletons: HashMap<String, Arc<AnimatedSkeleton>>,
  /// How long reading a batch of models takes, likewise.
  pub models_delay: Duration,
  /// Whether a batch of models fails as a whole rather than visual by visual.
  pub is_models_failing: bool,
  /// The nodes it answers as a read's inputs, by read; none by default.
  pub inputs: HashMap<WorldLevelRead, Vec<LoadNode<()>>>,
}

impl Default for TestLevelSource {
  fn default() -> Self {
    Self {
      key: None,
      sectors: 0,
      pack: Box::new(|_| Err(Self::none())),
      finish_packing: Box::new(|| {}),
      size: None,
      motions: HashMap::new(),
      sounds: WorldLevelSounds::default(),
      zones: WorldLevelZones::default(),
      sound_sink: Mutex::new(None),
      reads: Arc::default(),
      helpers_delay: Duration::ZERO,
      ai_map_delay: Duration::ZERO,
      hemi: None,
      fallback: None,
      spawn: None,
      visuals: Vec::new(),
      skeletons: HashMap::new(),
      models_delay: Duration::ZERO,
      is_models_failing: false,
      inputs: HashMap::new(),
    }
  }
}

impl TestLevelSource {
  /// What it answers for whatever it does not hold.
  pub(crate) fn none() -> XrfError {
    XrfError::not_found("nothing")
  }

  /// Creates an empty visual `name` with one-metre spheres at the origin.
  fn create_model(name: &str) -> RenderSpawnModel {
    let sphere: Sphere = Sphere {
      center: Vector3d::new(0.0, 0.0, 0.0),
      radius: 1.0,
    };

    RenderSpawnModel {
      name: name.to_owned(),
      package: VisualPackage {
        description: VisualDescription {
          version: 4,
          model_type: 0,
          model_type_label: String::new(),
          shader_id: 0,
          source_file: None,
          declared_bounds: VisualBounds {
            bounding_box: Aabb {
              min: Vector3d::new(-1.0, -1.0, -1.0),
              max: Vector3d::new(1.0, 1.0, 1.0),
            },
            bounding_sphere: sphere,
          },
          computed_bounds: None,
          submeshes: Vec::new(),
          bones: Vec::new(),
          motion_refs: Vec::new(),
          embedded_motions: Vec::new(),
          buffer_length: 0,
        },
        buffer: Vec::new(),
      },
      surfaces: Vec::new(),
      skeleton: None,
    }
  }
}

impl RenderAssetSource for TestLevelSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }
}

impl RenderLevelSource for TestLevelSource {
  fn get_sector_count(&self) -> u32 {
    self.sectors
  }

  fn get_surfaces(&self) -> &[XraySurfaceDescriptor] {
    &[]
  }
}

impl WorldLevelSource for TestLevelSource {
  fn get_scene_key(&self) -> Option<String> {
    self.key.clone()
  }

  fn launch_inputs(&self, _workers: &LoadWorkers, read: WorldLevelRead) -> Vec<LoadNode<()>> {
    self.inputs.get(&read).cloned().unwrap_or_default()
  }

  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage> {
    (self.pack)(sector)
  }

  fn finish_packing(&self) {
    (self.finish_packing)();
  }

  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<SectorSize>>> {
    Ok(self.size.clone())
  }

  fn read_lights(&self) -> XrfResult<LightsDescription> {
    self.reads.lights.fetch_add(1, Ordering::SeqCst);

    Err(Self::none())
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    self.reads.weather.fetch_add(1, Ordering::SeqCst);

    Err(Self::none())
  }

  fn read_weather_cycle(&self, _: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(Self::none())
  }

  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn> {
    self.reads.spawn.fetch_add(1, Ordering::SeqCst);

    self.spawn.clone().ok_or_else(Self::none)
  }

  /// No level objects, answered after `helpers_delay`.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    std::thread::sleep(self.helpers_delay);

    Ok(RenderLevelHelpers::default())
  }

  /// No AI map, answered after `ai_map_delay`.
  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    std::thread::sleep(self.ai_map_delay);

    Ok(None)
  }

  /// Returns each held visual as an empty model, every other one failed, for any pose, unlit, after `models_delay`.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<RenderSpawnModels> {
    self.reads.models.fetch_add(1, Ordering::SeqCst);
    std::thread::sleep(self.models_delay);

    if self.is_models_failing {
      return Err(Self::none());
    }

    let (held, missing): (Vec<&String>, Vec<&String>) = names.iter().partition(|name| self.visuals.contains(name));

    Ok(RenderSpawnModels {
      models: held.into_iter().map(|name| Self::create_model(name)).collect(),
      failures: missing
        .into_iter()
        .map(|name| RenderLoadFailure {
          name: name.clone(),
          reason: Self::none().to_string(),
        })
        .collect(),
    })
  }

  fn read_animations(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.skeletons.get(visual).cloned().ok_or_else(Self::none)
  }

  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>> {
    self.reads.details.fetch_add(1, Ordering::SeqCst);

    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>> {
    self.reads.particles.fetch_add(1, Ordering::SeqCst);

    Ok(None)
  }

  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    Ok(self.zones.clone())
  }

  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    self.hemi.clone()
  }

  fn get_fallback_hemisphere(&self) -> Option<StaticObjectHemisphere> {
    self.fallback
  }

  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    self.motions.get(name).cloned().ok_or_else(Self::none)
  }

  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    Ok(self.sounds.clone())
  }

  /// Returns every one-shot sound as found, one second long.
  fn read_sound(&self, reference: &str) -> WorldSound {
    crate::tests::sound::found(reference, 1)
  }

  fn open_sound(&self, _workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    self.sound_sink.lock().unwrap_or_else(PoisonError::into_inner).take()
  }
}

/// A viewport's world events sent nowhere, for a test attaching a viewport only to show it a level.
pub(crate) struct SilentSink;

impl WorldEventSink for SilentSink {
  fn send(&self, _: WorldViewportEvent) {}
}

/// Host provider returning the last view it was given.
#[derive(Default)]
pub(crate) struct HeldViewProvider {
  view: Mutex<WorldHostView>,
}

impl HeldViewProvider {
  pub(crate) fn set(&self, view: WorldHostView) {
    *self.view.lock().unwrap_or_else(PoisonError::into_inner) = view;
  }
}

impl WorldViewProvider for HeldViewProvider {
  fn read(&self, _: Instant) -> WorldHostView {
    *self.view.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

/// Skies asked for by a viewport whose frames no GPU draws.
pub(crate) struct NoSkies;

impl RenderSkyTextures for NoSkies {
  fn request_sky(&mut self, _: &RenderSky) -> bool {
    true
  }

  fn prefetch(&mut self, _: &str, _: WeatherTextureKind) {}
}

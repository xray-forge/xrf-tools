use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xray_anm::AnmFile;
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_material::Material;
use xrf_math::glam::Mat4;
use xrf_math::{Aabb, Affine3d, Sphere, Vector3d};
use xrf_particles::ParticleEngineProfile;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelAiMap, RenderLevelGrass, RenderLevelHelpers, RenderLevelSource, RenderLoadFailure,
  RenderSky, RenderSkyTextures, StaticObjectSkyVisibility, StaticSectorSize, WeatherTextureKind,
};
use xrf_skeleton::{Bone, Skeleton};
use xrf_streaming::{LoadNode, LoadWorkers};
use xrf_visual::{
  AnimatedSkeleton, HemiEstimator, LightDescription, LightSource, VisualBounds, VisualDescription, VisualDrawRange,
  VisualGeometry, VisualPackage, VisualSubmesh, VisualSubmeshContent,
};

use crate::contract::world_viewport_event::WorldViewportEvent;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::particle::world_level_particles::WorldLevelParticles;
use crate::host::particle::world_particle_placement::WorldParticlePlacement;
use crate::host::particle::world_particle_source::WorldParticleSource;
use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::spawn::world_level_spawn::WorldLevelSpawn;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::host::spawn::world_spawn_model::WorldSpawnModel;
use crate::host::spawn::world_spawn_models::WorldSpawnModels;
use crate::host::world_event_sink::WorldEventSink;
use crate::host::world_host_view::WorldHostView;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_sector::WorldSector;
use crate::host::world_view_provider::WorldViewProvider;
use crate::host::zone::world_level_zones::WorldLevelZones;
use crate::tests::level::particles::fixtures::{library, still};

/// Function that packs a sector of a test level.
pub(crate) type TestSectorPack = Box<dyn Fn(u32) -> XrfResult<WorldSector> + Send + Sync>;

/// Read counts of a test level, or of the sources sharing them.
#[derive(Default)]
pub(crate) struct TestLevelReads {
  pub lights: AtomicU32,
  pub weather: AtomicU32,
  pub spawn: AtomicU32,
  pub particles: AtomicU32,
  pub grass: AtomicU32,
  /// Batches that object lights were read in.
  pub object_lights: AtomicU32,
  /// Batches of models the spawn's visuals were read in.
  pub models: AtomicU32,
}

impl TestLevelReads {
  /// Returns the number of lights, weather, spawn, particle and grass reads so far.
  pub(crate) fn count(&self) -> [u32; 5] {
    [&self.lights, &self.weather, &self.spawn, &self.particles, &self.grass].map(|count| count.load(Ordering::SeqCst))
  }
}

/// Level holding only what a test gives it; any other read fails, and every read is counted in `reads`.
pub(crate) struct TestLevelSource {
  pub key: Option<String>,
  pub sectors: u32,
  pub pack: TestSectorPack,
  /// Called when a load's packing finishes; does nothing by default.
  pub finish_packing: Box<dyn Fn() + Send + Sync>,
  /// Sizes of the sectors, none by default.
  pub size: Option<Vec<StaticSectorSize>>,
  pub motions: HashMap<String, AnmFile>,
  pub sounds: WorldLevelSounds,
  pub zones: WorldLevelZones,
  /// Lights of the level, which cannot be read by default.
  pub lights: Option<Vec<LightDescription>>,
  /// Sink of the scene's sound frames, taken by the first scene that asks.
  pub sound_sink: Mutex<Option<Box<dyn WorldSoundSink>>>,
  pub reads: Arc<TestLevelReads>,
  /// Time taken to read the helpers, for a slow worker on a loaded machine.
  pub helpers_delay: Duration,
  /// Time taken to read the AI map.
  pub ai_map_delay: Duration,
  /// Estimator of the camera's hemi, none by default.
  pub hemi: Option<Arc<HemiEstimator>>,
  /// Lighting of objects without an estimator, none by default.
  pub fallback: Option<StaticObjectSkyVisibility>,
  /// Effect placed at the level's origin, which has no particles by default.
  pub particles: Option<String>,
  /// Spawn to return, none by default.
  pub spawn: Option<WorldLevelSpawn>,
  /// Visuals read as empty models, empty by default; any other fails.
  pub visuals: Vec<String>,
  /// Skeletons of the visuals by name, empty by default; any other fails.
  pub skeletons: HashMap<String, Arc<AnimatedSkeleton>>,
  /// Time taken to read a batch of models.
  pub models_delay: Duration,
  /// Whether a batch of models fails as a whole rather than visual by visual.
  pub is_models_failing: bool,
  /// Nodes returned as the inputs of each read, none by default.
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
      lights: None,
      sound_sink: Mutex::new(None),
      reads: Arc::default(),
      helpers_delay: Duration::ZERO,
      ai_map_delay: Duration::ZERO,
      hemi: None,
      fallback: None,
      particles: None,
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
  /// Bone of [`Self::one_bone_skeleton`].
  pub(crate) const BONE: &str = "bip01_bone_00";

  /// Creates a skeleton of the bone [`Self::BONE`] alone.
  pub(crate) fn one_bone_skeleton() -> Arc<AnimatedSkeleton> {
    Arc::new(AnimatedSkeleton::new(
      Skeleton {
        bones: vec![Bone::new(Self::BONE, None, Affine3d::IDENTITY)],
      },
      Vec::new(),
    ))
  }

  /// Returns the error of a read of something the level does not hold.
  pub(crate) fn none() -> XrfError {
    XrfError::not_found("nothing")
  }

  /// Creates a submesh without a triangle that makes its model a skinned one.
  fn create_skinned_submesh() -> VisualSubmesh {
    VisualSubmesh {
      index: 0,
      model_type: 0,
      model_type_label: String::new(),
      texture_name: None,
      shader_name: None,
      content: VisualSubmeshContent::Packed {
        geometry: VisualGeometry {
          vertex_count: 0,
          index_count: 0,
          is_skinned: true,
          detail_levels: vec![VisualDrawRange { start: 0, count: 0 }],
          bounds: Self::create_bounds(),
        },
      },
    }
  }

  pub(crate) fn create_bounds() -> VisualBounds {
    VisualBounds {
      bounding_box: Aabb {
        min: Vector3d::new(-1.0, -1.0, -1.0),
        max: Vector3d::new(1.0, 1.0, 1.0),
      },
      bounding_sphere: Sphere {
        center: Vector3d::new(0.0, 0.0, 0.0),
        radius: 1.0,
      },
    }
  }

  /// Creates an empty visual `name` with one-metre spheres at the origin.
  pub(crate) fn create_model(name: &str) -> WorldSpawnModel {
    WorldSpawnModel {
      name: name.to_owned(),
      package: VisualPackage {
        description: VisualDescription {
          version: 4,
          model_type: 0,
          model_type_label: String::new(),
          shader_id: 0,
          source_file: None,
          declared_bounds: Self::create_bounds(),
          computed_bounds: None,
          submeshes: Vec::new(),
          bones: Vec::new(),
          motion_refs: Vec::new(),
          embedded_motions: Vec::new(),
        },
        meshes: Vec::new(),
      },
      materials: Vec::new(),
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

  fn get_materials(&self) -> &[Material] {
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

  fn pack_sector(&self, sector: u32) -> XrfResult<WorldSector> {
    (self.pack)(sector)
  }

  fn finish_packing(&self) {
    (self.finish_packing)();
  }

  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<StaticSectorSize>>> {
    Ok(self.size.clone())
  }

  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    self.reads.lights.fetch_add(1, Ordering::SeqCst);

    self.lights.clone().ok_or_else(Self::none)
  }

  /// Gives each light a main one at the object's own place, and a second above it when it has an ambient one.
  fn read_object_lights(&self, lights: &[WorldObjectLight]) -> XrfResult<Vec<Vec<LightDescription>>> {
    self.reads.object_lights.fetch_add(1, Ordering::SeqCst);

    Ok(
      lights
        .iter()
        .map(|WorldObjectLight { light, .. }| {
          let count: u8 = if light.ambient.is_some() { 2 } else { 1 };

          (0..count)
            .map(|index| LightDescription {
              kind: light.kind,
              position: Vector3d::new(0.0, f32::from(index), 0.0),
              direction: Vector3d::new(0.0, 0.0, -1.0),
              right: Vector3d::new(1.0, 0.0, 0.0),
              color: light.color,
              range: light.range,
              range_jitter: 0.0,
              cone: light.cone,
              near: light.near,
              projector: None,
              animator: None,
              animator_scale: 0.0,
              is_shadowed: light.is_shadowed,
              source: LightSource::Lamp,
              volumetric: None,
            })
            .collect()
        })
        .collect(),
    )
  }

  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    self.reads.weather.fetch_add(1, Ordering::SeqCst);

    Err(Self::none())
  }

  fn read_weather_cycle(&self, _: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(Self::none())
  }

  fn read_spawn(&self) -> XrfResult<WorldLevelSpawn> {
    self.reads.spawn.fetch_add(1, Ordering::SeqCst);

    self.spawn.clone().ok_or_else(Self::none)
  }

  /// Returns no level objects, after `helpers_delay`.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    std::thread::sleep(self.helpers_delay);

    Ok(RenderLevelHelpers::default())
  }

  /// Returns no AI map, after `ai_map_delay`.
  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    std::thread::sleep(self.ai_map_delay);

    Ok(None)
  }

  /// Returns each held visual as [`Self::read_spawn_models`] does, with one bone for those in `skeletons`.
  fn read_skinned_models(&self, names: &[String]) -> XrfResult<WorldSpawnModels> {
    let mut read: WorldSpawnModels = self.read_spawn_models(names, None)?;

    for model in read
      .models
      .iter_mut()
      .filter(|model| self.skeletons.contains_key(&model.name))
    {
      model.package.description.submeshes = vec![Self::create_skinned_submesh()];
      model.package.meshes = vec![Some(Arc::default())];
      model.skeleton = Some(WorldModelSkeleton {
        binds: vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
        pairs: vec![(0, 0)],
      });
    }

    Ok(read)
  }

  /// Returns each held visual as an empty unlit model for any pose, and fails every other one, after `models_delay`.
  fn read_spawn_models(&self, names: &[String], _: Option<&str>) -> XrfResult<WorldSpawnModels> {
    self.reads.models.fetch_add(1, Ordering::SeqCst);
    std::thread::sleep(self.models_delay);

    if self.is_models_failing {
      return Err(Self::none());
    }

    let (held, missing): (Vec<&String>, Vec<&String>) = names.iter().partition(|name| self.visuals.contains(name));

    Ok(WorldSpawnModels {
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

  fn read_grass(&self) -> XrfResult<Option<RenderLevelGrass>> {
    self.reads.grass.fetch_add(1, Ordering::SeqCst);

    Ok(None)
  }

  fn read_particles(&self) -> XrfResult<Option<WorldLevelParticles>> {
    self.reads.particles.fetch_add(1, Ordering::SeqCst);

    Ok(self.particles.as_ref().map(|name| WorldLevelParticles {
      library: library(vec![still(name)]),
      profile: ParticleEngineProfile::new(XrayEngine::Vanilla, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT),
      placements: vec![WorldParticlePlacement {
        source: WorldParticleSource::Static { name: name.clone() },
        transform: Mat4::IDENTITY.to_cols_array(),
        motion: None,
      }],
      sprites: Vec::new(),
      collider: None,
    }))
  }

  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    Ok(self.zones.clone())
  }

  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    self.hemi.clone()
  }

  fn get_fallback_hemisphere(&self) -> Option<StaticObjectSkyVisibility> {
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
    crate::tests::sound::fixtures::found(reference, 1)
  }

  fn open_sound(&self, _workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    self.sound_sink.lock().unwrap_or_else(PoisonError::into_inner).take()
  }
}

/// Event sink that drops every event.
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

/// Skies of a viewport whose frames no GPU draws.
pub(crate) struct NoSkies;

impl RenderSkyTextures for NoSkies {
  fn request_sky(&mut self, _: &RenderSky) -> bool {
    true
  }

  fn prefetch(&mut self, _: &str, _: WeatherTextureKind) {}
}

pub(crate) const NOON: u32 = 12 * 3600;

pub(crate) fn keyframe(time: u32, sun: f32) -> WeatherDescriptor {
  WeatherDescriptor {
    time,
    sky_texture: format!("sky\\sky_{time}"),
    sky_texture_env: format!("sky\\sky_{time}#small"),
    sky_color: [1.0; 3],
    sky_rotation: 0.0,
    clouds_texture: String::new(),
    clouds_color: [0.0; 4],
    clouds_rotation: 0.0,
    far_plane: 1000.0,
    fog_color: [0.5; 3],
    fog_density: 0.5,
    fog_distance: 900.0,
    rain_density: 0.0,
    rain_color: [0.5; 3],
    wind_speed: 0.0,
    wind_direction: 0.0,
    hemi_color: [0.4, 0.4, 0.4, 1.0],
    sun_color: [sun; 3],
    ambient_color: [0.02; 3],
    ambient: None,
    sun: None,
    sun_direction: Some([0.0, -1.0, 0.0]),
    is_sun_fixed: false,
    sun_azimuth: 0.0,
    sun_shafts_intensity: 0.0,
    water_intensity: 1.0,
    tree_amplitude: 0.005,
    tree_speed: 1.0,
    tree_rotation: 10.0,
    tree_wave: [0.1, 0.01, 0.11],
    thunderbolt_collection: None,
    thunderbolt_period: 0.0,
    thunderbolt_duration: 0.0,
    hemi_vibrance: 1.0,
    hemi_contrast: 1.0,
    wet_surface_factor: 0.0,
    volumetric_intensity_factor: 1.0,
    volumetric_distance_factor: 1.0,
    bloom_threshold: 3.5,
    bloom_exposure: 3.0,
    bloom_sky_intensity: 0.6,
  }
}

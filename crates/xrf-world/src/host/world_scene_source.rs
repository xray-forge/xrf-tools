use std::sync::Arc;

use xray_anm::AnmFile;
use xrf_engine_target::XrayEngine;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Aabb;
use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelAiMap, RenderLevelHelpers, RenderSceneGrass, StaticObjectSkyVisibility,
  StaticSectorSize,
};
use xrf_streaming::{LoadNode, LoadWorkers};
use xrf_visual::{AnimatedSkeleton, HemiEstimator, LightDescription};

use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::particle::world_level_particles::WorldLevelParticles;
use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::spawn::world_level_spawn::WorldLevelSpawn;
use crate::host::spawn::world_spawn_models::WorldSpawnModels;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_sector::WorldSector;
use crate::host::zone::world_level_zones::WorldLevelZones;

/// Source of a scene for the world, such as an open level or a single model: the application reads its parts on demand,
/// on loader threads.
///
/// Each part is read when the scene opens, and again when a newer source reloads it. Calls may come from several
/// threads at once. A source gives its objects; every other part is empty by default. The renderer reads the textures
/// through [`RenderAssetSource`].
pub trait WorldSceneSource: RenderAssetSource {
  /// Returns the key shared by every source of the same level, so viewports showing it share one scene and a newer
  /// source can take it over. `None` for a source that is not shared.
  fn get_scene_key(&self) -> Option<String> {
    None
  }

  /// Returns the engine whose rules the level's lights follow: the stock one unless the source reads a game's level.
  fn get_engine(&self) -> XrayEngine {
    XrayEngine::default()
  }

  /// Launches on `workers` the shared reads that `read` depends on, each at most once at a time, and returns their
  /// nodes.
  ///
  /// A shared read is one that several loads, or several jobs of one load, take from the source. The load runs only
  /// after the nodes settle, so it never waits on another load inside the pool. A failed input is reported by the load,
  /// which reads it again. Called on the thread that starts the load; returns none by default.
  fn launch_inputs(&self, _workers: &LoadWorkers, _read: WorldLevelRead) -> Vec<LoadNode<()>> {
    Vec::new()
  }

  /// Returns the number of the level's sectors, each read by [`WorldSceneSource::pack_sector`]; none by default.
  fn get_sector_count(&self) -> u32 {
    0
  }

  /// Packs the geometry of one sector; called from several loader threads at once.
  ///
  /// # Errors
  ///
  /// Returns an error when the sector cannot be packed.
  fn pack_sector(&self, sector: u32) -> XrfResult<WorldSector> {
    Err(XrfError::not_found(format!("No sector {sector} to pack")))
  }

  /// Reads the upper bound of the geometry each sector packs into, in sector order, before any sector is packed.
  ///
  /// The largest sectors are then packed first, and the scene allocates its geometry once from the sum. With `None`,
  /// the default, sectors are packed in order and the scene grows as they arrive.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's sectors cannot be described.
  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<StaticSectorSize>>> {
    Ok(None)
  }

  /// Releases the data that only [`WorldSceneSource::pack_sector`] reads, once a load has packed or failed every
  /// sector.
  ///
  /// It is not called for a load without sectors or one dropped early. Another load of the source may still pack
  /// sectors during or after the call, which must not fail. Does nothing by default.
  fn finish_packing(&self) {}

  /// Reads the level's own lights and those of its spawned lamps.
  ///
  /// Their projector textures are read later through [`xrf_renderer_contract::RenderAssetSource::read_texture`].
  ///
  /// # Errors
  ///
  /// Returns an error when the lights cannot be collected.
  fn read_lights(&self) -> XrfResult<Vec<LightDescription>> {
    Ok(Vec::new())
  }

  /// Reads the lights that objects of a host give, those of each in its own space, in the order of `lights`. The
  /// default gives none.
  ///
  /// A light whose visual or bone cannot be found is at its object's own place.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's files cannot be searched.
  fn read_object_lights(&self, lights: &[WorldObjectLight]) -> XrfResult<Vec<Vec<LightDescription>>> {
    Ok(vec![Vec::new(); lights.len()])
  }

  /// Reads the data shared by every weather of the level, when a viewport shows the level.
  ///
  /// Skies are read later through [`xrf_renderer_contract::RenderAssetSource::read_texture`].
  ///
  /// # Errors
  ///
  /// Returns an error when the game's environment configs cannot be read.
  fn read_weather(&self) -> XrfResult<WorldLevelWeather> {
    Ok(WorldLevelWeather::default())
  }

  /// Reads a cycle that [`WorldSceneSource::read_weather`] names, with its keyframes sorted by time.
  ///
  /// # Errors
  ///
  /// Returns an error for a cycle the game does not have, or configs that cannot be read.
  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>> {
    Err(XrfError::not_found(format!("No weather '{name}' to play")))
  }

  /// Reads the objects of the level's spawn that the viewer draws.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's spawn cannot be read.
  fn read_spawn(&self) -> XrfResult<WorldLevelSpawn>;

  /// Reads the level objects drawn as helpers, reloaded together with the spawn; none by default.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's objects cannot be read.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    Ok(RenderLevelHelpers::default())
  }

  /// Reads and poses a batch of visuals named by [`WorldSceneSource::read_spawn`] or a provider.
  ///
  /// `pose` names the cycle whose first frame poses them, `idle` for `None`; a visual without it uses the bind pose. An
  /// unreadable visual is skipped and reported by the application. The world lights the objects itself
  /// ([`WorldSceneSource::read_hemi`]).
  ///
  /// # Errors
  ///
  /// Returns an error when no visual can be read for a shared reason.
  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<WorldSpawnModels>;

  /// Reads a batch of visuals that a provider animates ([`crate::WorldObjectModel::is_animated`]).
  ///
  /// A skinned one keeps its skin and skeleton, for the renderer to pose by [`WorldSceneSource::read_animations`]. The
  /// default reads them in their `idle` pose, not animated.
  ///
  /// # Errors
  ///
  /// Returns an error when no visual can be read for a shared reason.
  fn read_skinned_models(&self, names: &[String]) -> XrfResult<WorldSpawnModels> {
    self.read_spawn_models(names, None)
  }

  /// Reads the level's grass, with its slots planted on the collision form; `None` for a level without a detail
  /// library.
  ///
  /// # Errors
  ///
  /// Returns an error when the library or the collision form cannot be read.
  fn read_grass(&self) -> XrfResult<Option<RenderSceneGrass>> {
    Ok(None)
  }

  /// Reads the level's AI map for the debug views; `None` for a level without one or a source without a level.
  ///
  /// # Errors
  ///
  /// Returns an error when the map exists but cannot be read.
  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    Ok(None)
  }

  /// Reads the level's particle systems, placed ones and those of its zones; `None` for a source without a level.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's particle library cannot be read.
  fn read_particles(&self) -> XrfResult<Option<WorldLevelParticles>> {
    Ok(None)
  }

  /// Reads the level's zones that slow down far from the camera, reloaded together with the spawn; none for a source
  /// without a level.
  ///
  /// Their idle lights, particles and sounds follow them.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's spawn cannot be read.
  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    Ok(WorldLevelZones::default())
  }

  /// Reads the estimator of the light an object receives anywhere in the level, as `CROS_impl` computes it.
  ///
  /// Its sky value at the camera sets the indoor share of the fog, the indoor test of ambient effects and the loudness
  /// of rain. It is reloaded with the particles but read separately, so a level with unreadable particles still has it.
  /// `None` leaves the camera always outdoors; the application reports the failure.
  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    None
  }

  /// Returns the lighting of every object when [`WorldSceneSource::read_hemi`] gives no estimator.
  ///
  /// A viewer without a level uses an open sky ([`StaticObjectSkyVisibility::OPEN`]). `None`, the default, keeps each
  /// model's own vertex lighting.
  fn get_fallback_hemisphere(&self) -> Option<StaticObjectSkyVisibility> {
    None
  }

  /// Reads the skeleton of a skinned visual and the motion libraries it names, each library parsed once for all
  /// visuals.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual without a skeleton to animate, or files that cannot be read.
  fn read_animations(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    Err(XrfError::not_found(format!("No motions for '{visual}' to play")))
  }

  /// Reads the bounding box of a visual, in engine-space model coordinates: the one its `.ogf` declares
  /// (`ogf_header::bb`), or that of what is drawn for a glTF model.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or read.
  fn read_visual_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    Err(XrfError::not_found(format!("No bounds for '{visual}'")))
  }

  /// Reads the object motion that moves a spawned object (`CObjectAnimator::Load`), by the name its spawn gives.
  ///
  /// # Errors
  ///
  /// Returns an error for a motion that cannot be found or read.
  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    Err(XrfError::not_found(format!("No object motion '{name}' to play")))
  }

  /// Reads the level's static sounds and music tracks, with the info of each sound's file; empty for a source without a
  /// level.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's sounds cannot be read.
  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    Ok(WorldLevelSounds::default())
  }

  /// Reads the sound `reference` names for a host one-shot sound: a path under `sounds` without the extension, or
  /// the full path of a file.
  ///
  /// It has no info when the file is missing or the source plays no sounds.
  fn read_sound(&self, reference: &str) -> WorldSound {
    WorldSound::new(reference, None)
  }

  /// Opens the sink of the scene's sound frames, once, when a viewport first shows the level; `None` for a silent
  /// source.
  ///
  /// Parallel reads of the sound run on `workers`.
  fn open_sound(&self, _workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    None
  }
}

use std::sync::Arc;

use xrf_anm::AnmFile;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Aabb;
use xrf_renderer_contract::{
  RenderLevelAiMap, RenderLevelDetails, RenderLevelHelpers, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderSpawnModels, StaticObjectHemisphere,
};
use xrf_streaming::{LoadNode, LoadWorkers};
use xrf_visual::{AnimatedSkeleton, HemiEstimator, LightsDescription, SectorPackage, SectorSize};

use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::zone::world_level_zones::WorldLevelZones;

/// An open level as the world plays it: the application reads its parts on demand, on the renderer's loader threads,
/// and the world hands what the scene draws to the renderer, which reads the rest through [`RenderLevelSource`].
pub trait WorldLevelSource: RenderLevelSource {
  /// What every source of the same level names, a next source of it included, so the viewports showing it share one
  /// scene and a next source moves onto it; none for a source no other shares, as a model posed for one viewport is.
  fn get_scene_key(&self) -> Option<String> {
    None
  }

  /// Launches on `workers` the shared reads `read` takes, each once while it is on its way, and returns their nodes,
  /// called on the thread that starts a load: the load runs only once they settled, so it finds them built rather than
  /// waiting on another load's build inside the pool. A shared read is one several loads, or the jobs of one, read
  /// through the source; its failure is the load's to report, as it reads it again. None by default.
  fn launch_inputs(&self, _workers: &LoadWorkers, _read: WorldLevelRead) -> Vec<LoadNode<()>> {
    Vec::new()
  }

  /// One sector's geometry, packed, called from loader threads side by side.
  ///
  /// # Errors
  ///
  /// Returns an error when the sector cannot be packed.
  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage>;

  /// The most geometry packing each sector yields, in sector order, called from a loader thread as the level opens
  /// before any sector is packed: the largest are packed first and the scene sizes its geometry once by their sum. None
  /// where the source cannot tell, as by default: the sectors are packed in order and the scene grows as they land.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's sectors cannot be described.
  fn read_sector_sizes(&self) -> XrfResult<Option<Vec<SectorSize>>> {
    Ok(None)
  }

  /// Lets go of what only [`WorldLevelSource::pack_sector`] reads, called from a loader thread once every sector of a
  /// load was packed or failed; a load of no sectors, or one dropped before its end, does not call it. A sector may
  /// still be packed after or meanwhile, by another load of the source, and must not fail for it. Nothing by default.
  fn finish_packing(&self) {}

  /// The level's lights, its own and its spawned lamps', called from a loader thread as the level opens and again for a
  /// next source that reloads them; their projectors are read through
  /// [`xrf_renderer_contract::RenderAssetSource::read_texture`] after.
  ///
  /// # Errors
  ///
  /// Returns an error when they cannot be collected.
  fn read_lights(&self) -> XrfResult<LightsDescription>;

  /// What every weather of the level plays with, called from a loader thread as a viewport shows the level and again
  /// for a next source that reloads it; its skies are read through
  /// [`xrf_renderer_contract::RenderAssetSource::read_texture`] after.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's environment configs cannot be read.
  fn read_weather(&self) -> XrfResult<WorldLevelWeather>;

  /// One cycle of the level's game by name, its keyframes sorted by time, called from a loader thread.
  ///
  /// # Errors
  ///
  /// Returns an error for a cycle the game does not have, or configs that cannot be read.
  fn read_weather_cycle(&self, name: &str) -> XrfResult<Vec<WeatherDescriptor>>;

  /// The objects of the level's spawn the viewer draws, called from a loader thread as the level opens and again for a
  /// next source that reloads them.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's spawn cannot be read.
  fn read_spawn(&self) -> XrfResult<RenderLevelSpawn>;

  /// The level objects the viewer draws helpers for, called from a loader thread as the level opens and again with
  /// the spawn for a next source that reloads it; none for a source with no level objects.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's objects cannot be read.
  fn read_helpers(&self) -> XrfResult<RenderLevelHelpers> {
    Ok(RenderLevelHelpers::default())
  }

  /// Reads and poses a batch of visuals named by [`WorldLevelSource::read_spawn`] or a provider, on loader threads; the
  /// world lights the objects standing as them ([`WorldLevelSource::read_hemi`]). Unreadable visuals are skipped and
  /// reported by the application.
  /// `pose` names the posing cycle (a provider passes a creature's), defaulting to `idle`; visuals without it use the
  /// bind pose.
  ///
  /// # Errors
  ///
  /// Returns an error when no visual can be read for a shared reason.
  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<RenderSpawnModels>;

  /// Reads a batch of visuals a provider animates ([`crate::WorldObjectModel::is_animated`]) as
  /// [`WorldLevelSource::read_spawn_models`] does, a skinned one's skin kept with its skeleton for the renderer to pose
  /// by [`WorldLevelSource::read_animations`]. The default reads them in their `idle` instead, standing still.
  ///
  /// # Errors
  ///
  /// Returns an error when no visual can be read for a shared reason.
  fn read_skinned_models(&self, names: &[String]) -> XrfResult<RenderSpawnModels> {
    self.read_spawn_models(names, None)
  }

  /// The level's grass, its slots planted onto its collision form and its models dressed, called from a loader thread
  /// as the level opens and again for a next source that reloads it; none for a level without a detail library.
  ///
  /// # Errors
  ///
  /// Returns an error when the library or the collision form cannot be read.
  fn read_details(&self) -> XrfResult<Option<RenderLevelDetails>>;

  /// The level's AI map, which the debug views show over the ground, called from a loader thread as the level opens and
  /// again for a next source that reloads it; none for a level without one or a source with no level.
  ///
  /// # Errors
  ///
  /// Returns an error when the map is there and cannot be read.
  fn read_ai_map(&self) -> XrfResult<Option<RenderLevelAiMap>> {
    Ok(None)
  }

  /// The level's particle systems, planted and played by its zones, called from a loader thread as the level opens and
  /// again for a next source that reloads them; none for a source with no level.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's particle library cannot be read.
  fn read_particles(&self) -> XrfResult<Option<RenderLevelParticles>>;

  /// The level's zones that slow while the camera stands far, which their idle lights, particles and sounds follow,
  /// called from a loader thread as the level opens and again with the spawn for a next source that reloads it; none
  /// for a source with no level.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's spawn cannot be read.
  fn read_zones(&self) -> XrfResult<WorldLevelZones> {
    Ok(WorldLevelZones::default())
  }

  /// How the level lights an object standing anywhere, `CROS_impl`'s estimate, whose sky the camera's hemi is read
  /// from: the fog's indoor share, the ambient effects' indoor test and the rain's loudness. Called from a loader
  /// thread as the level opens and again with the particles for a next source that reloads them, apart from them, so a
  /// level whose particles do not read still has it; none where it cannot be built, its failure reported by the
  /// application, which leaves the camera always outdoors.
  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    None
  }

  /// The lighting every object stands in where [`WorldLevelSource::read_hemi`] has no estimator: a viewer's open sky
  /// ([`StaticObjectHemisphere::OPEN`]) where no level stands about its objects. The default, none, leaves each model's
  /// own vertex lighting.
  fn get_fallback_hemisphere(&self) -> Option<StaticObjectHemisphere> {
    None
  }

  /// What a skinned visual plays motions on, its skeleton and the libraries it names, each library parsed once for
  /// every visual naming it, called from a loader thread for a visual whose model came with a skeleton.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual without a skeleton to animate, or files that cannot be read.
  fn read_animations(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    Err(XrfError::not_found(format!("No motions for '{visual}' to play")))
  }

  /// The box around a visual its header declares (`ogf_header::bb`), in engine-space model terms, called from a loader
  /// thread; it reads the header alone.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or whose header cannot be read.
  fn read_visual_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    Err(XrfError::not_found(format!("No bounds for '{visual}'")))
  }

  /// An object motion a spawned object moves along (`CObjectAnimator::Load`), by the name its spawn gives, called from
  /// a loader thread.
  ///
  /// # Errors
  ///
  /// Returns an error for a motion that cannot be found or read.
  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    Err(XrfError::not_found(format!("No object motion '{name}' to play")))
  }

  /// The level's static sounds and music tracks, each sound's file read for what the engine reads of it, called from
  /// a loader thread as the level opens; none for a source with no level.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's sounds cannot be read.
  fn read_sounds(&self) -> XrfResult<WorldLevelSounds> {
    Ok(WorldLevelSounds::default())
  }

  /// Reads the sound `reference` names (relative to `sounds\`, no extension) for a host one-shot sound; without info
  /// when the file is missing or the source plays no sounds.
  fn read_sound(&self, reference: &str) -> WorldSound {
    WorldSound::new(reference, None)
  }

  /// Where the scene's sound frames go, asked once, the first time a viewport shows its level; none for a source that
  /// is not heard.
  /// What the sound reads in parallel runs on the pool given.
  fn open_sound(&self, _workers: &LoadWorkers) -> Option<Box<dyn WorldSoundSink>> {
    None
  }
}

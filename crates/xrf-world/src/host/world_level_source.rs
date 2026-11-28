use std::sync::Arc;

use xrf_anm::AnmFile;
use xrf_environment::WeatherDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer::{
  RenderLevelAiMap, RenderLevelDetails, RenderLevelHelpers, RenderLevelParticles, RenderLevelSource, RenderLevelSpawn,
  RenderMotion, RenderSpawnModels,
};
use xrf_visual::{HemiEstimator, LightsDescription, SectorPackage};

use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::sink::world_sound_sink::WorldSoundSink;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_weather::WorldLevelWeather;

/// An open level as the world plays it: the application reads its parts on demand, on the renderer's loader threads,
/// and the world hands what the scene draws to the renderer, which reads the rest through [`RenderLevelSource`].
pub trait WorldLevelSource: RenderLevelSource {
  /// What every source of the same level names, a next source of it included, so the viewports showing it share one
  /// scene and a next source moves onto it; none for a source no other shares, as a model posed for one viewport is.
  fn get_scene_key(&self) -> Option<String> {
    None
  }

  /// One sector's geometry, packed, called from loader threads side by side.
  ///
  /// # Errors
  ///
  /// Returns an error when the sector cannot be packed.
  fn pack_sector(&self, sector: u32) -> XrfResult<SectorPackage>;

  /// The level's lights, its own and its spawned lamps', called from a loader thread as the level opens and again for a
  /// next source that reloads them; their projectors are read through
  /// [`xrf_renderer::RenderAssetSource::read_texture`] after.
  ///
  /// # Errors
  ///
  /// Returns an error when they cannot be collected.
  fn read_lights(&self) -> XrfResult<LightsDescription>;

  /// What every weather of the level plays with, called from a loader thread as a viewport shows the level and again
  /// for a next source that reloads it; its skies are read through
  /// [`xrf_renderer::RenderAssetSource::read_texture`] after.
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

  /// A batch of the visuals [`WorldLevelSource::read_spawn`] or a feed named, posed, and how the level lights the
  /// objects standing as them, called from loader threads; a visual that cannot be read is left out, and reported by
  /// the application. Each is posed by the first frame of the cycle `pose` names, which a feed gives a creature by its
  /// kind; none, as for every spawned object, poses it by its `idle` cycle. A visual without the cycle stands in its
  /// bind pose.
  ///
  /// # Errors
  ///
  /// Returns an error when none of them can be read for a reason they share.
  fn read_spawn_models(&self, names: &[String], pose: Option<&str>) -> XrfResult<RenderSpawnModels>;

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

  /// How the level lights an object standing anywhere, `CROS_impl`'s estimate, which the camera's hemi is read from:
  /// the fog's indoor share, the ambient effects' indoor test and the rain's loudness. Called from a loader thread as the
  /// level opens and again with the particles for a next source that reloads them, apart from them, so a level
  /// whose particles do not read still has it; none where it cannot be built, its failure reported by the application,
  /// which leaves the camera always outdoors.
  fn read_hemi(&self) -> Option<Arc<HemiEstimator>> {
    None
  }

  /// One motion of the skinned model [`WorldLevelSource::read_spawn_models`] gave a skeleton, baked, called from a
  /// loader thread; a level's spawned models are posed already and have none.
  ///
  /// # Errors
  ///
  /// Returns an error for a motion the model does not have, or files that cannot be read.
  fn read_motion(&self, name: &str) -> XrfResult<RenderMotion> {
    Err(XrfError::new_not_found_error(format!("No motion '{name}' to play")))
  }

  /// An object motion a spawned object moves along (`CObjectAnimator::Load`), by the name its spawn gives, called from
  /// a loader thread.
  ///
  /// # Errors
  ///
  /// Returns an error for a motion that cannot be found or read.
  fn read_object_motion(&self, name: &str) -> XrfResult<AnmFile> {
    Err(XrfError::new_not_found_error(format!(
      "No object motion '{name}' to play"
    )))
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

  /// The sound `reference` names (`sounds\` relative, no extension), its file read for what the engine reads of it, as
  /// a host's own cue plays it; without info where the file is missing or the source plays no sounds.
  fn read_sound(&self, reference: &str) -> WorldSound {
    WorldSound::new(reference, None)
  }

  /// Where the scene's sound frames go, asked once as its level starts playing; none for a source that is not heard.
  fn open_sound(&self) -> Option<Box<dyn WorldSoundSink>> {
    None
  }
}

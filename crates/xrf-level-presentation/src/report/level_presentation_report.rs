use std::fmt::Display;
use std::time::Instant;

use xrf_definition::DefinitionIssues;
use xrf_level_source::{LevelReport, LevelSource};
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{LevelParts, RenderSceneId, RenderViewportId};
use xrf_sound_definition::SoundDefinitions;
use xrf_visual::{SectorDescription, SectorPackage};

use crate::objects::LevelObjectsDescription;

/// Log messages for showing and playing levels.
pub struct LevelPresentationReport;

impl LevelPresentationReport {
  /// Packed sector size past which it is logged.
  const LARGE_SECTOR_BYTES: usize = 256 * 1024 * 1024;

  /// Logs that a level is shown in a viewport.
  pub fn showing(source: &LevelSource, viewport: RenderViewportId) {
    log::info!("Showing level {} in native viewport {viewport}", source.get_label());
  }

  /// Logs a packed sector, louder when it is too large.
  pub(crate) fn packed_sector(package: &SectorPackage) {
    let description: &SectorDescription = &package.description;

    if !description.skipped.is_empty() {
      log::warn!(
        "Sector {} left out {} drawables, first: {}",
        description.sector,
        description.skipped.len(),
        description.skipped[0].reason
      );
    }

    if package.buffer.len() >= Self::LARGE_SECTOR_BYTES {
      log::warn!(
        "Sector {} packed to {}, which is past what a viewer should hold several of: this level's sectors are not a \
         streaming unit",
        description.sector,
        xrf_units::format_bytes(package.buffer.len() as u64)
      );
    }
  }

  /// Logs that configs are unreadable, so zones are unlit and lamps keep their spawn flags.
  pub(crate) fn missing_sections(error: &impl Display) {
    log::warn!("No zone or artefact lights, no lamp sections, and no artefact hidden until detected: {error}");
  }

  /// Logs that the spawn is unreadable, so no object is listed.
  pub(crate) fn missing_level_objects(source: &LevelSource, error: &impl Display) {
    log::warn!("No level objects for {}: {error}", source.get_label());
  }

  /// Logs that the spawn graph is unreadable, so no patrol or graph point is listed.
  pub(crate) fn missing_level_graph(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "No patrol paths, graph points or directions of level changers for {}: {error}",
      source.get_label()
    );
  }

  /// Logs the object count and the visuals they are drawn as.
  pub(crate) fn level_objects(source: &LevelSource, objects: &LevelObjectsDescription, started: Instant) {
    log::info!(
      "Described the objects of {} in {}: {} objects, {} visuals",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      objects.objects.len(),
      objects.visuals.len()
    );
  }

  /// Logs the hemi estimator's inputs and build time.
  pub(crate) fn hemi(source: &LevelSource, lights: usize, started: Instant) {
    log::info!(
      "Built the spawned objects' lighting of {} in {}: {lights} compiled point lights",
      source.get_label(),
      xrf_units::format_duration(started.elapsed())
    );
  }

  /// Logs that the collision form is unreadable, so objects are lit as under open sky.
  pub(crate) fn missing_hemi(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "Spawned objects of {} are lit as under the open sky: {error}",
      source.get_label()
    );
  }

  /// Logs that compiled lights are unreadable, so they light no spawned object.
  pub(crate) fn unreadable_lights(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "Compiled lights of {} light no spawned object: {error}",
      source.get_label()
    );
  }

  /// Logs placed particle systems and their described effects.
  pub(crate) fn particles(
    source: &LevelSource,
    library: &ParticleLibrary,
    placements: usize,
    effects: usize,
    started: Instant,
  ) {
    log::info!(
      "Placed the particle systems of {} in {}: {placements} placed, {effects} effects described of {} effects and \
       {} groups",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      library.get_effect_count(),
      library.get_group_count()
    );
  }

  /// Logs effects or groups missing from the particle library, which play nothing.
  pub(crate) fn unknown_particles(names: &[&str]) {
    log::warn!(
      "{} particle systems are not in the library and play nothing: {}",
      names.len(),
      LevelReport::name_a_few(names)
    );
  }

  /// Logs that zones play no particles because the spawn is unreadable.
  pub(crate) fn missing_zone_particles(source: &LevelSource, error: &impl Display) {
    log::warn!("Zones of {} play no particles: {error}", source.get_label());
  }

  /// Logs that zones play no sound because the spawn or sound configs are unreadable.
  pub(crate) fn missing_zone_sounds(source: &LevelSource, error: &impl Display) {
    log::warn!("Zones of {} play no sound: {error}", source.get_label());
  }

  /// Logs where the level's sounds take their settings from.
  pub(crate) fn sound_settings(source: &LevelSource, definitions: &SoundDefinitions) {
    if definitions.has_rules() {
      log::info!(
        "Sounds of {} play by {} rules and {} presets, not by the comments in their files",
        source.get_label(),
        definitions.table.count_rules(),
        definitions.table.count_presets()
      );
    } else {
      log::info!(
        "Sounds of {} play by the comments in their files, without rules",
        source.get_label()
      );
    }
  }

  /// Logs that the definitions of sounds cannot be read, so the sounds play by the comments in their files.
  pub(crate) fn unreadable_sound_definitions(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "The definitions of the sounds of {} cannot be read: {error}",
      source.get_label()
    );
  }

  /// Logs each issue of the definitions of sounds.
  pub(crate) fn sound_definition_issues(issues: &DefinitionIssues) {
    for issue in issues {
      log::warn!("Definitions of sounds: {issue}");
    }
  }

  /// Logs that the collision form is unreadable, so particles collide with nothing.
  pub(crate) fn missing_particle_collision(source: &LevelSource, error: &impl Display) {
    log::warn!("Particles of {} collide with nothing: {error}", source.get_label());
  }

  /// Logs that surfaces could not be resolved, so every surface draws flat.
  pub(crate) fn unresolved_surfaces(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "The surfaces of level {} cannot be resolved, so they draw flat: {error}",
      source.get_label()
    );
  }

  /// Logs that a shown level keeps its picture while its session re-reads it.
  pub fn follow_deriving(source: &LevelSource) {
    log::info!(
      "Level {} stays as drawn while its session reads it again",
      source.get_label()
    );
  }

  /// Logs that a shown level keeps its picture since the session kept the snapshot at `revision`.
  pub fn follow_kept(source: &LevelSource, revision: impl Display) {
    log::info!(
      "Level {} stays as drawn: its session kept revision {revision}",
      source.get_label()
    );
  }

  /// Logs that a shown level's scene followed its session to `revision`, restreamed or reloading `reload`.
  pub fn followed(
    source: &LevelSource,
    revision: impl Display,
    scene: Option<RenderSceneId>,
    reload: Option<LevelParts>,
  ) {
    log::info!(
      "Level {} follows revision {revision} in scene {scene:?}: {}",
      source.get_label(),
      reload.map_or_else(
        || String::from("streamed afresh"),
        |reload| format!("reloading {reload:?}")
      )
    );
  }

  /// Logs that the rain model is unreadable, so rain draws no splashes.
  pub(crate) fn undrawn_rain(error: &impl Display) {
    log::warn!("Rain splashes are not drawn: {error}");
  }

  /// Logs that the colour animation library is unreadable, so thunderbolts are uncoloured.
  pub(crate) fn uncoloured_thunderbolts(file: &str, error: &impl Display) {
    log::warn!("Thunderbolts are not coloured, '{file}' does not read: {error}");
  }

  /// Logs that a thunderbolt model is not drawn.
  pub(crate) fn undrawn_thunderbolt_model(name: &str, error: &impl Display) {
    log::warn!("Thunderbolt model '{name}' is not drawn: {error}");
  }
}

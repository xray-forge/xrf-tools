use std::fmt::Display;
use std::path::Path;
use std::time::{Duration, Instant};

use xrf_engine_target::XrayEngineResolution;
use xrf_level::LevelShaderEntry;
use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::{LevelParts, RenderSceneId, RenderViewportId};
use xrf_session::SessionSnapshot;
use xrf_spawn::SpawnLevelObjects;
use xrf_visual::{LightsDescription, SectorDescription, SectorInstanceGroup, SectorOutline, SectorPackage};

use crate::level::{LevelEntry, LevelSource, SelectedLevel};
use crate::objects::LevelObjectsDescription;
use crate::parts::{LevelStart, LevelTextureReference};
use crate::report::named_surface::NamedSurface;

/// Log messages for reading and showing levels.
pub struct LevelReport;

impl LevelReport {
  /// Names listed in a log line before switching to a count.
  const LISTED_NAMES: usize = 6;

  /// Packed sector size past which it is logged.
  const LARGE_SECTOR_BYTES: usize = 256 * 1024 * 1024;

  /// Logs how many levels the roots hold and how many draw.
  pub fn listed_levels(entries: &[LevelEntry], started: Instant) {
    log::info!(
      "Listed {} levels in {}, {} of them with render geometry",
      entries.len(),
      xrf_units::format_duration(started.elapsed()),
      entries.iter().filter(|entry| entry.has_geometry).count()
    );
  }

  /// Logs that an open has begun.
  pub fn opening(source: &LevelSource) {
    log::info!("Opening level: {}", source.get_label());
  }

  /// Logs that a bundle was read and the engine its configs are read as.
  pub fn reading(source: &LevelSource, engine: &XrayEngineResolution) {
    log::info!("Reading level {} as {}", source.get_label(), engine.describe());
  }

  /// Logs that a level is shown in a viewport.
  pub fn showing(source: &LevelSource, viewport: RenderViewportId) {
    log::info!("Showing level {} in native viewport {viewport}", source.get_label());
  }

  /// Logs an open's result, its surfaces and textures, and any warnings.
  pub fn opened(
    opened: &SessionSnapshot<SelectedLevel>,
    surfaces: &[XraySurfaceDescriptor],
    textures: &[LevelTextureReference],
    started: Instant,
  ) {
    let selected: &SelectedLevel = &opened.value;
    let source: &LevelSource = &selected.source;

    log::info!(
      "Opened level {} in {}: {} sectors, {} visuals, {} drawable, {} textures, {} surfaces, {} inputs read",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      selected.outlines.len(),
      selected.visuals.visuals.len(),
      selected.visuals.count_drawable(),
      textures.len(),
      surfaces.len(),
      opened.inputs.len()
    );

    Self::sectors(source, &selected.outlines);
    Self::unresolved(source, textures);
    Self::surfaces(source, &Self::named_surfaces(selected, surfaces));
  }

  /// Lists surfaces the table uses, each with its shader.
  fn named_surfaces<'a>(selected: &'a SelectedLevel, surfaces: &'a [XraySurfaceDescriptor]) -> Vec<NamedSurface<'a>> {
    let Some(shaders) = selected.level.shaders.as_ref() else {
      return Vec::new();
    };

    shaders
      .entries
      .iter()
      .zip(surfaces)
      .filter_map(|(entry, surface)| match entry {
        LevelShaderEntry::Reference(reference) => Some(NamedSurface {
          shader: reference.shader.as_str(),
          surface,
        }),
        LevelShaderEntry::Empty | LevelShaderEntry::Malformed(_) => None,
      })
      .collect()
  }

  /// Logs the sector split, since few huge sectors cannot stream.
  fn sectors(source: &LevelSource, outlines: &[SectorOutline]) {
    if outlines.is_empty() {
      return;
    }

    let reached: usize = outlines.iter().map(|outline| outline.drawables as usize).sum();

    log::info!(
      "Sectors of {} reach {} drawables, {} each on average, largest {}",
      source.get_label(),
      reached,
      reached / outlines.len(),
      outlines.iter().map(|outline| outline.drawables).max().unwrap_or(0)
    );
  }

  /// Logs unresolved references, naming a few.
  fn unresolved(source: &LevelSource, textures: &[LevelTextureReference]) {
    let unresolved: Vec<&str> = textures
      .iter()
      .filter(|it| it.logical_path.is_none())
      .map(|it| it.reference.as_str())
      .collect();

    if unresolved.is_empty() {
      return;
    }

    log::warn!(
      "Level {} names {} of {} textures the searched roots hold nothing for: {}",
      source.get_label(),
      unresolved.len(),
      textures.len(),
      Self::name_a_few(&unresolved)
    );
  }

  /// Logs how many surfaces read alpha, are detailed, or are unknown to both library and scripts.
  fn surfaces(source: &LevelSource, surfaces: &[NamedSurface<'_>]) {
    let alpha: usize = surfaces
      .iter()
      .filter(|named| named.surface.draw != XraySurfaceDraw::Opaque)
      .count();
    let detailed: usize = surfaces.iter().filter(|named| named.surface.detail.is_some()).count();
    let undescribed: Vec<&str> = surfaces
      .iter()
      .filter(|named| {
        !matches!(
          named.surface.declaration,
          XraySurfaceDeclaration::Described { .. } | XraySurfaceDeclaration::Scripted { .. }
        )
      })
      .map(|named| named.shader)
      .collect();

    log::info!(
      "Level {} draws {} of {} surfaces with alpha and {} with a detail texture",
      source.get_label(),
      alpha,
      surfaces.len(),
      detailed
    );

    if !undescribed.is_empty() {
      log::warn!(
        "Level {} names {} shaders neither the library nor a script could describe, so they draw opaque: {}",
        source.get_label(),
        undescribed.len(),
        Self::name_a_few(&undescribed)
      );
    }
  }

  /// Logs where a level opens and the source of that start.
  pub(crate) fn start(source: &LevelSource, start: Option<&LevelStart>) {
    match start {
      Some(start) => log::info!(
        "Level {} opens at {:?}, from its {:?}",
        source.get_label(),
        start.position,
        start.origin
      ),
      None => log::info!(
        "Level {} names nowhere to open, so a viewer frames it",
        source.get_label()
      ),
    }
  }

  /// Logs a packed sector, louder when it is too large.
  pub(crate) fn packed_sector(package: &SectorPackage, started: Instant) {
    let description: &SectorDescription = &package.description;
    let instances: u32 = description
      .instances
      .iter()
      .map(|group: &SectorInstanceGroup| group.instance_count)
      .sum();

    log::debug!(
      "Packed sector {} in {}: {} vertices, {} indices, {} draws, {} instanced meshes standing {} times, {}",
      description.sector,
      xrf_units::format_duration(started.elapsed()),
      description.geometry.vertex_count,
      description.geometry.index_count,
      description.sections.len(),
      description.instances.len(),
      instances,
      xrf_units::format_bytes(package.buffer.len() as u64)
    );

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
        "Sector {} packed to {}, which is past what a viewer should hold several of: this level's sectors are not a streaming unit",
        description.sector,
        xrf_units::format_bytes(package.buffer.len() as u64)
      );
    }
  }

  /// Logs a level's spawn share and how much of the spawn was unreadable.
  pub(crate) fn spawn(level: &str, file: &str, read: &SpawnLevelObjects, started: Instant) {
    log::info!(
      "Read the spawn of {level} in {}: {} of {} objects, {} arrivals",
      xrf_units::format_duration(started.elapsed()),
      read.objects.len(),
      read.total,
      read.arrivals.len()
    );

    if let Some(first) = read.skipped.first() {
      log::warn!(
        "Skipped {} of the {} objects of '{file}', as they could not be read; the first, object {}: {}",
        read.skipped.len(),
        read.total,
        first.index,
        first.reason
      );
    }
  }

  /// Logs how many spawned objects are left out as new game releases.
  pub(crate) fn new_game_releases(level: &str, released: usize) {
    if released > 0 {
      log::info!("Marked {released} spawned objects of {level} that a new game releases");
    }
  }

  /// Logs that the new game release list is unreadable, so those objects are drawn.
  pub(crate) fn unreadable_releases(file: &str, error: &impl Display) {
    log::warn!("Objects '{file}' releases on a new game are kept, as it is unreadable: {error}");
  }

  /// Logs how many resolved sections the level keeps.
  pub(crate) fn sections(source: &LevelSource, kept: usize, resolved: usize, read_in: Duration) {
    log::info!(
      "Read the configs of {} in {}: kept {kept} of {resolved} sections",
      source.get_label(),
      xrf_units::format_duration(read_in)
    );
  }

  /// Logs named sections missing from the configs, whose objects light and play nothing.
  pub(crate) fn missing_sections_named(source: &LevelSource, missing: &[&str]) {
    if missing.is_empty() {
      return;
    }

    log::warn!(
      "Level {} spawns objects of {} sections 'system.ltx' lacks, which light and play nothing: {}",
      source.get_label(),
      missing.len(),
      Self::name_a_few(missing)
    );
  }

  /// Logs that configs are unreadable, so zones are unlit and lamps keep their spawn flags.
  pub(crate) fn missing_sections(error: &impl Display) {
    log::warn!("No zone or artefact lights, no lamp sections, and no artefact hidden until detected: {error}");
  }

  /// Logs that the light animation library is unreadable, so no light animates.
  pub(crate) fn unreadable_animations(file: &str, error: &impl Display) {
    log::warn!("No light is animated, as '{file}' is unreadable: {error}");
  }

  /// Logs that the spawn is unreadable, so only the level's own lights remain.
  pub(crate) fn missing_spawned_lights(source: &LevelSource, error: &impl Display) {
    log::warn!("No spawned lights for {}: {error}", source.get_label());
  }

  /// Logs a level's lights and how many belong to detector-hidden artefacts.
  pub(crate) fn lights(source: &LevelSource, lights: &LightsDescription, started: Instant) {
    log::info!(
      "Collected lights of {} in {}: {} lights ({} of artefacts a detector reveals), {} animators, {} projectors",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      lights.lights.len(),
      lights
        .lights
        .iter()
        .filter(|light| light.source.is_detector_hidden())
        .count(),
      lights.animators.len(),
      lights.projectors.len()
    );
  }

  /// Logs that the spawn is unreadable, so no object is listed.
  pub(crate) fn missing_level_objects(source: &LevelSource, error: &impl Display) {
    log::warn!("No level objects for {}: {error}", source.get_label());
  }

  /// Logs that the spawn graph is unreadable, so no patrol or graph point is listed.
  pub(crate) fn missing_level_graph(source: &LevelSource, error: &impl Display) {
    log::warn!("No patrol paths or graph points for {}: {error}", source.get_label());
  }

  /// Logs that a companion file is unreadable, so its placements are not listed.
  pub(crate) fn unreadable_placements(source: &LevelSource, error: &impl Display) {
    log::warn!("Placements of {} left out: {error}", source.get_label());
  }

  /// Logs that a spawned visual is unreadable and not drawn.
  pub(crate) fn undrawn_visual(name: &str, error: &impl Display) {
    log::warn!("Spawned visual '{name}' is not drawn: {error}");
  }

  /// Logs that a visual's rest cycle is empty, so it stands in bind pose.
  pub(crate) fn empty_rest_motion(name: &str, motion: &str) {
    log::debug!("Spawned visual '{name}' has an empty '{motion}' cycle, so it stands in its bind pose");
  }

  /// Logs that a visual's rest cycle failed to bake, so it stands in bind pose.
  pub(crate) fn bind_rest_pose(name: &str, error: &impl Display) {
    log::debug!("Spawned visual '{name}' stands in its bind pose: {error}");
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

  /// Logs that the collision form was read and its ray hierarchy built.
  pub(crate) fn collision(source: &LevelSource, triangles: usize, read: Duration, started: Instant) {
    log::info!(
      "Built the collision form of {} in {} ({} reading it): {triangles} triangles",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      xrf_units::format_duration(read)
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

  /// Logs that the material library is unreadable, so all collision is solid.
  pub(crate) fn unreadable_materials(file: &str, error: &impl Display) {
    log::warn!("Every collision triangle is taken as solid ground, as '{file}' is unreadable: {error}");
  }

  /// Names the first few of `names` and counts the rest, for a one-line log.
  fn name_a_few(names: &[&str]) -> String {
    let listed: String = names
      .iter()
      .take(Self::LISTED_NAMES)
      .copied()
      .collect::<Vec<&str>>()
      .join(", ");

    match names.len().saturating_sub(Self::LISTED_NAMES) {
      0 => listed,
      rest => format!("{listed} and {rest} more"),
    }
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
      "Placed the particle systems of {} in {}: {placements} placed, {effects} effects described of {} effects and {} groups",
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
      Self::name_a_few(names)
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

  /// Logs that `level.env_mod` is unreadable, so weather plays without local overrides.
  pub(crate) fn unreadable_modifiers(source: &LevelSource, error: &impl Display) {
    log::warn!("Level {} weather modifiers were not read: {error}", source.get_label());
  }

  /// Logs that the level's `weathers` names no cycle the game has, so it starts in the game's own `start`.
  pub(crate) fn unfollowed_weathers(source: &LevelSource, key: &str, start: &str) {
    log::warn!(
      "Level {} weathers '{key}' names no cycle the game has, so it starts in '{start}'",
      source.get_label()
    );
  }

  /// Logs that `level.ltx` is unreadable, so no map is placed.
  pub(crate) fn unreadable_map(source: &LevelSource, error: &impl Display) {
    log::warn!("Level {} places no map: {error}", source.get_label());
  }

  /// Logs that the collision form is unreadable for the start, so every eye counts as under open sky.
  pub(crate) fn unreadable_open_sky(source: &LevelSource, error: &impl Display) {
    log::warn!(
      "Level {} takes every start as under the open sky: {error}",
      source.get_label()
    );
  }

  /// Logs that the console is read from an installation's `user.ltx`.
  pub(crate) fn console_read(path: &Path) {
    log::info!("Reading the game's console from {}", path.display());
  }

  /// Logs that the installation's console or its fsgame file is unreadable, so only the shipped defaults apply.
  pub(crate) fn unreadable_console(path: &Path, error: &impl Display) {
    log::warn!(
      "The game's console is its shipped defaults alone, as {} does not read: {error}",
      path.display()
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

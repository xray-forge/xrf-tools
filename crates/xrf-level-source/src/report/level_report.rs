use std::fmt::Display;
use std::path::Path;
use std::time::{Duration, Instant};

use xray_level::LevelShaderEntry;
use xray_spawn::SpawnLevelObjects;
use xrf_definition::DefinitionIssues;
use xrf_engine_target::XrayEngineResolution;
use xrf_material_xray_import::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw};
use xrf_model_definition::ClipSetSource;
use xrf_session::SessionSnapshot;
use xrf_visual::{LightDescription, SectorOutline};

use crate::level::{LevelEntry, LevelSource, SelectedLevel};
use crate::parts::{LevelStart, LevelTextureReference};
use crate::report::named_surface::NamedSurface;

/// Log messages for reading levels.
pub struct LevelReport;

impl LevelReport {
  /// Most names a log line lists before counting the rest.
  const LISTED_NAMES: usize = 6;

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

  /// Logs that a bundle was read, and the engine its configs are read as.
  pub fn reading(source: &LevelSource, engine: &XrayEngineResolution) {
    log::info!("Reading level {} as {}", source.get_label(), engine.describe());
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

  /// Logs how many surfaces read alpha, are detailed, or are known to neither the library nor scripts.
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

  /// Logs that the lists of what a new game releases are unreadable, so those objects are drawn.
  pub(crate) fn unreadable_releases(error: &impl Display) {
    log::warn!("Objects that a new game releases are kept: {error}");
  }

  /// Logs how many resolved sections the level keeps.
  pub(crate) fn sections(source: &LevelSource, kept: usize, resolved: usize, read_in: Duration) {
    log::info!(
      "Read the configs of {} in {}: kept {kept} of {resolved} sections",
      source.get_label(),
      xrf_units::format_duration(read_in)
    );
  }

  /// Logs named sections missing from the configs, whose objects have no light or sound.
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

  /// Logs that the light animation library is unreadable, so no light animates.
  pub(crate) fn unreadable_animations(file: &str, error: &impl Display) {
    log::warn!("No light is animated, as '{file}' is unreadable: {error}");
  }

  /// Logs that the spawn is unreadable, so only the level's own lights remain.
  pub(crate) fn missing_spawned_lights(source: &LevelSource, error: &impl Display) {
    log::warn!("No spawned lights for {}: {error}", source.get_label());
  }

  /// Logs a level's lights and how many belong to detector-hidden artefacts.
  pub(crate) fn lights(source: &LevelSource, lights: &[LightDescription], started: Instant) {
    let count =
      |is_counted: fn(&LightDescription) -> bool| -> usize { lights.iter().filter(|light| is_counted(light)).count() };

    log::info!(
      "Collected lights of {} in {}: {} lights ({} of artefacts a detector reveals, {} animated, {} with a projector)",
      source.get_label(),
      xrf_units::format_duration(started.elapsed()),
      lights.len(),
      count(|light| light.source.is_detector_hidden()),
      count(|light| light.animator.is_some()),
      count(|light| light.projector.is_some())
    );
  }

  /// Logs that a companion file is unreadable, so its placements are not listed.
  pub(crate) fn unreadable_placements(source: &LevelSource, error: &impl Display) {
    log::warn!("Placements of {} left out: {error}", source.get_label());
  }

  /// Logs that a spawned visual is unreadable and not drawn.
  pub(crate) fn undrawn_visual(name: &str, error: &impl Display) {
    log::warn!("Spawned visual '{name}' is not drawn: {error}");
  }

  /// Logs that an authored model is refused, and a box is drawn for it.
  pub(crate) fn refused_visual(name: &str, error: &impl Display) {
    log::warn!("Authored model '{name}' is refused, so a box is drawn in its place: {error}");
  }

  /// Logs that a definition replaces a material which the model's file does not have.
  pub(crate) fn unused_material_remap(name: &str, material: &str) {
    log::warn!("Authored model '{name}' replaces the material {material}, which its file does not have");
  }

  /// Logs that the clip set `set` is refused, so no model plays it.
  pub(crate) fn refused_clip_set(set: &ClipSetSource, error: &impl Display) {
    log::warn!("The clip set '{}' of {} is not played: {error}", set.name, set.path);
  }

  /// Logs that the definitions of models cannot be read, so each model is found by its file alone.
  pub(crate) fn unreadable_model_definitions(error: &impl Display) {
    log::warn!("The definitions of models cannot be read: {error}");
  }

  /// Logs each issue of the definitions of models.
  pub(crate) fn model_definition_issues(issues: &DefinitionIssues) {
    for issue in issues {
      log::warn!("Definitions of models: {issue}");
    }
  }

  /// Logs that a visual's rest cycle is empty, so it stands in bind pose.
  pub(crate) fn empty_rest_motion(name: &str, motion: &str) {
    log::debug!("Spawned visual '{name}' has an empty '{motion}' cycle, so it stands in its bind pose");
  }

  /// Logs that a visual's rest cycle failed to bake, so it stands in bind pose.
  pub(crate) fn bind_rest_pose(name: &str, error: &impl Display) {
    log::debug!("Spawned visual '{name}' stands in its bind pose: {error}");
  }

  /// Logs that the collision form was read and parsed.
  pub(crate) fn collision_form(source: &LevelSource, faces: usize, started: Instant) {
    log::info!(
      "Read the collision form of {} in {}: {faces} faces",
      source.get_label(),
      xrf_units::format_duration(started.elapsed())
    );
  }

  /// Logs that the collision tracer is ready, restored or built.
  pub(crate) fn collision(source: &LevelSource, triangles: usize, started: Instant) {
    log::info!(
      "The collision tracer of {} is ready in {}: {triangles} triangles",
      source.get_label(),
      xrf_units::format_duration(started.elapsed())
    );
  }

  /// Logs that the material library is unreadable, so all collision is solid.
  pub fn unreadable_materials(file: &str, error: &impl Display) {
    log::warn!("Every collision triangle is taken as solid ground, as '{file}' is unreadable: {error}");
  }

  /// Names the first few of `names` and counts the rest, for a one-line log.
  pub fn name_a_few(names: &[&str]) -> String {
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

  /// Logs that `level.env_mod` is unreadable, so weather plays without local overrides.
  pub(crate) fn unreadable_modifiers(source: &LevelSource, error: &impl Display) {
    log::warn!("Level {} weather modifiers were not read: {error}", source.get_label());
  }

  /// Logs that the level's `weathers` names no cycle the game has, so it starts in `start`.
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
}

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_editable_level::{EditableLevelGuid, EditableLevelPart};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedBatch, format_path};
use xrf_job::{JobHandle, JobScope};
use xrf_object_rawdata::ObjectProvenance;
use xrf_spawn::LevelSpawnFile;

use crate::entities::level_entity_conversion::LevelEntityConversion;
use crate::level_object_library::LevelObjectLibrary;
use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_decompile_game_spawn::LevelDecompileGameSpawn;
use crate::scene::level_decompile_geometry::LevelDecompileGeometry;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_decompile_report::LevelDecompileReport;
use crate::scene::level_decompile_report_tool::LevelDecompileReportTool;
use crate::scene::level_decompile_request::LevelDecompileRequest;
use crate::scene::level_decompile_sources::LevelDecompileSources;
use crate::scene::level_decompile_surfaces::LevelDecompileSurfaces;
use crate::scene::level_scene_decompile::LevelSceneDecompile;
use crate::scene::level_scene_draft::LevelSceneDraft;
use crate::scene::level_scene_listing::LevelSceneListing;
use crate::scene::level_scene_sources::LevelSceneSources;
use crate::scene::level_scene_write::LevelSceneWrite;
use crate::scene::steps::level_ai_map_step::LevelAiMapStep;
use crate::scene::steps::level_bundle_step::LevelBundleStep;
use crate::scene::steps::level_companion_step::LevelCompanionStep;
use crate::scene::steps::level_detail_step::LevelDetailStep;
use crate::scene::steps::level_game_spawn::LevelGameSpawn;
use crate::scene::steps::level_game_step::LevelGameStep;
use crate::scene::steps::level_geometry_step::LevelGeometryStep;
use crate::scene::steps::level_map_step::LevelMapStep;
use crate::scene::steps::level_scene_step::LevelSceneStep;

/// Decompiles a level's directory into a Level Editor scene, running its steps in turn over one draft: map settings,
/// geometry, glows and lights, passed-through parts, details, AI map, ways and spawn points.
///
/// Every step's files are read once and hashed into the scene's GUID, so decompiling the same level twice gives the
/// same scene.
pub struct LevelSceneDecompiler;

impl LevelSceneDecompiler {
  /// The owner the scene's `[level_tag]` names.
  pub const OWNER: &'static str = LevelSceneDraft::OWNER;

  /// What a job reports a decompile under: its steps, each named as its detail, and the writing after them.
  pub const PROGRESS_STEPS: &'static str = "steps";
  pub const PROGRESS_WRITE: &'static str = "write";

  /// Each step's name in a job's detail: reading the directory, then the steps in the order they run.
  const STEP_NAMES: [&'static str; 8] = [
    "Reading the level",
    "Map settings",
    "Geometry, sectors and portals",
    "Glows and lights",
    "Passed-through parts",
    "Details",
    "AI map",
    "Ways and spawn points",
  ];

  /// The files of a level's directory the decompile reads, every step's, in the order the steps run.
  pub fn get_source_files() -> Vec<&'static str> {
    let mut files: Vec<&'static str> = [
      LevelMapStep::FILES,
      LevelGeometryStep::FILES,
      LevelBundleStep::FILES,
      LevelCompanionStep::FILES,
      LevelDetailStep::FILES,
      LevelAiMapStep::FILES,
      LevelGameStep::FILES,
    ]
    .concat();
    let mut seen: Vec<&'static str> = Vec::with_capacity(files.len());

    files.retain(|file| {
      let is_new: bool = !seen.contains(file);

      seen.push(file);
      is_new
    });
    files
  }

  /// The files every step reads by what their names hold.
  fn get_listings() -> Vec<LevelSceneListing> {
    [
      LevelMapStep::LISTINGS,
      LevelGeometryStep::LISTINGS,
      LevelBundleStep::LISTINGS,
      LevelCompanionStep::LISTINGS,
      LevelDetailStep::LISTINGS,
      LevelAiMapStep::LISTINGS,
      LevelGameStep::LISTINGS,
    ]
    .concat()
  }

  /// Whether a decompile reads the file at `path` in a level's directory, `/` between directories: one of
  /// [`Self::get_source_files`], or one a step reads by what its name holds.
  pub fn is_source_file(path: &str) -> bool {
    match path.split_once('/') {
      Some((directory, name)) => Self::get_listings()
        .iter()
        .any(|listing| listing.directory == directory && (listing.takes)(name)),
      None => Self::get_source_files().contains(&path),
    }
  }

  /// The files of the level in `directory` a decompile reads, by their paths in it.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory a step reads whole cannot be listed.
  pub(crate) fn list_source_files(directory: &Path) -> XrfResult<Vec<String>> {
    let mut files: Vec<String> = Self::get_source_files()
      .into_iter()
      .filter(|name| directory.join(name).is_file())
      .map(String::from)
      .collect();

    for listing in Self::get_listings() {
      files.extend(listing.list(directory)?);
    }

    Ok(files)
  }

  /// Decompiles the level of `sources`: a part per tool whose compiled file it holds, the geometry's objects, and the
  /// main file.
  ///
  /// # Errors
  ///
  /// Returns an error when the level holds none of [`Self::get_source_files`], a file is not what its name says, the
  /// game spawn cannot be read or lacks an objects chunk or graph, or a step refuses its data.
  pub fn decompile(sources: LevelDecompileSources, options: &LevelDecompileOptions) -> XrfResult<LevelSceneDecompile> {
    Self::decompile_with(sources, options, &JobHandle::inert())
  }

  /// [`Self::decompile`], reporting each step to `job` and stopping once it is cancelled: between steps, and between
  /// the objects of a library walk.
  ///
  /// # Errors
  ///
  /// As [`Self::decompile`], or a cancelled error once `job` is cancelled.
  pub fn decompile_with(
    sources: LevelDecompileSources,
    options: &LevelDecompileOptions,
    job: &JobHandle,
  ) -> XrfResult<LevelSceneDecompile> {
    let steps: JobScope = job.enter(Self::PROGRESS_STEPS, Some(Self::STEP_NAMES.len() as u64));
    let begin = |index: usize| -> XrfResult {
      if index > 0 {
        steps.advance();
      }

      job.check_cancelled()?;
      job.set_detail(Some(String::from(Self::STEP_NAMES[index])));

      Ok(())
    };

    begin(0)?;

    let LevelDecompileSources {
      level,
      files,
      game_spawn,
      game_materials,
      compiler_shaders,
    } = sources;
    let files: BTreeMap<String, Vec<u8>> = files
      .into_iter()
      .filter(|(path, _)| Self::is_source_file(path))
      .collect();

    if !Self::get_source_files().iter().any(|name| files.contains_key(*name)) {
      return Err(XrfError::not_found(format!(
        "The level {level} holds none of the files a scene decompiles from"
      )));
    }

    let mut sources: LevelSceneSources = LevelSceneSources::new(files);
    let game_spawn: Option<LevelGameSpawn> = game_spawn.map(|file| LevelGameSpawn::read(&file, &level)).transpose()?;
    let guid: EditableLevelGuid = sources.get_guid(game_spawn.as_ref().and_then(LevelGameSpawn::get_guid_hash));
    let spawn: Option<LevelSpawnFile> =
      sources.take_read(LevelEntityConversion::SPAWN_FILE_NAME, LevelSpawnFile::read_from_bytes)?;
    let respawn: Option<LevelSpawnFile> = sources.take_read(
      LevelEntityConversion::RESPAWN_FILE_NAME,
      LevelSpawnFile::read_from_bytes,
    )?;
    let object_library: LevelObjectLibrary = LevelObjectLibrary::list(&options.libraries)?;
    let mut draft: LevelSceneDraft = LevelSceneDraft::new(
      guid,
      &options.name,
      game_spawn,
      spawn,
      respawn,
      object_library,
      job.clone(),
    );

    draft.game_materials = game_materials;
    draft.compiler_shaders = compiler_shaders;

    begin(1)?;
    LevelMapStep::decompile(&mut sources, options, &mut draft)?;
    begin(2)?;
    LevelGeometryStep::decompile(&mut sources, options, &mut draft)?;
    begin(3)?;
    LevelBundleStep::decompile(&mut sources, options, &mut draft)?;
    begin(4)?;
    LevelCompanionStep::decompile(&mut sources, options, &mut draft)?;
    begin(5)?;
    LevelDetailStep::decompile(&mut sources, options, &mut draft)?;
    begin(6)?;
    LevelAiMapStep::decompile(&mut sources, options, &mut draft)?;
    begin(7)?;
    LevelGameStep::decompile(&mut sources, options, &mut draft)?;
    steps.advance();

    Ok(draft.finish(options, &sources))
  }

  /// Decompiles `request.source` into the scene `request.destination`, writes its objects and textures under their
  /// roots, and reports what was written.
  ///
  /// # Errors
  ///
  /// Returns an error when the request does not resolve; unforced, before the level is read, when the scene or one of
  /// the level's objects exists ([`LevelDecompileRequest::get_scene_outputs`],
  /// [`LevelDecompileRequest::get_object_outputs`]); when the decompile fails or is cancelled; unforced, when a library
  /// copy or texture it writes exists; when a link the request's policy refuses stands where a file goes; or when a
  /// file does not write or a stale one is not removed.
  pub fn decompile_to_path(request: &LevelDecompileRequest, job: &JobHandle) -> XrfResult<LevelDecompileReport> {
    let options: LevelDecompileOptions = request.get_options()?;
    let (source, destination) = (&request.source, &request.destination);
    let (objects, textures) = (request.get_objects_root(), request.get_textures_root());
    let (scene_outputs, object_outputs) = (request.get_scene_outputs()?, request.get_object_outputs()?);

    scene_outputs.ensure_free(request.is_forced)?;
    object_outputs.ensure_free(request.is_forced)?;

    let decompiled: LevelSceneDecompile = Self::decompile_with(request.read_sources()?, &options, job)?;
    // Resolved before anything is removed or written, so a name that would leave its root refuses the whole run.
    let written_scene: Vec<PathBuf> = decompiled.get_written_scene_paths(destination)?;
    let written_objects: Vec<PathBuf> = decompiled.get_written_object_paths(&objects)?;
    let mut existing: Vec<PathBuf> = decompiled.get_existing_object_paths(&objects)?;

    existing.extend(decompiled.get_existing_texture_paths(&textures)?);

    if !request.is_forced
      && let Some(existing) = existing.first()
    {
      return Err(XrfError::invalid(format!(
        "{} already exists; overwrite to replace the scene's objects and textures",
        format_path(existing)
      )));
    }

    job.check_cancelled()?;

    let mut removed: Vec<PathBuf> = Vec::new();

    {
      let _writing: JobScope = job.enter(Self::PROGRESS_WRITE, None);

      job.set_detail(Some(format_path(destination).to_string()));

      // Checked and staged before anything is removed, so a link the policy refuses or a file that does not write
      // leaves the earlier scene whole.
      let write: LevelSceneWrite<'_> = decompiled.check_write(destination, &objects, &textures, request.link_policy)?;
      let batch: StagedBatch = decompiled.stage_checked(write)?;

      // The parts an earlier scene had and this one has not go first: the editor would read them as this scene's. Other
      // files in the part directory are the user's, read by no editor.
      removed.extend(scene_outputs.remove_stale_where(&written_scene, |path| {
        path
          .file_name()
          .and_then(OsStr::to_str)
          .is_some_and(EditableLevelPart::is_part_file_name)
      })?);
      decompiled.scene.check_writable(destination)?;
      batch.publish()?;
      // The family's names are the SDK's too: only what a decompile's sidecar marks is this run's to remove.
      removed.extend(object_outputs.remove_stale_where(&written_objects, ObjectProvenance::is_decompiled)?);
    }

    Ok(LevelDecompileReport {
      source: format_path(source).to_string(),
      destination: format_path(destination).to_string(),
      sidecar: format_path(&LevelSceneProvenance::sidecar_path(destination)).to_string(),
      sources: decompiled
        .provenance
        .sources
        .iter()
        .map(|source| source.file.clone())
        .collect(),
      tools: decompiled
        .scene
        .tools
        .iter()
        .map(|tool| {
          Ok(LevelDecompileReportTool {
            name: tool.name.clone(),
            objects: match tool.parts.first() {
              Some(EditableLevelPart::Text(part)) => Some(part.get_objects()?.len()),
              _ => None,
            },
          })
        })
        .collect::<XrfResult<_>>()?,
      inferred: decompiled.provenance.inferred,
      findings: decompiled.provenance.findings,
      game_spawn: request
        .get_game_spawn()?
        .zip(decompiled.provenance.game_spawn)
        .map(|(path, root)| LevelDecompileGameSpawn {
          file: format_path(&path).to_string(),
          objects: root.objects,
          disagreements: root.disagreements.len(),
          update_packets: root.update_packets.len(),
        }),
      objects_root: format_path(&objects).to_string(),
      textures_root: format_path(&textures).to_string(),
      textures: decompiled.textures.len(),
      removed: removed.iter().map(|path| format_path(path).to_string()).collect(),
      geometry: decompiled.provenance.geometry.map(|geometry| LevelDecompileGeometry {
        objects: geometry.objects.len(),
        stats: geometry.stats,
        surfaces: geometry.surfaces.map(|surfaces| LevelDecompileSurfaces {
          exact_triangles: surfaces.exact_triangles,
          traced_triangles: surfaces.traced_triangles,
          uncollided_triangles: surfaces.uncollided_triangles,
          compiler_shaders: surfaces.compiler_shaders.len(),
          unknown_game_materials: surfaces.unknown_game_materials.len(),
        }),
      }),
    })
  }
}

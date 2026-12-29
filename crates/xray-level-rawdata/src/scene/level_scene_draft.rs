use xray_editable_level::{
  EditableBuildParams, EditableLevelCamera, EditableLevelFile, EditableLevelGuid, EditableLevelOptions,
  EditableLevelScene, EditableSceneTool,
};
use xray_level::LevelAiIdentity;
use xray_object_rawdata::ObjectProvenance;
use xray_spawn::LevelSpawnFile;
use xrf_job::JobHandle;

use crate::details::level_detail_library::LevelDetailLibrary;
use crate::entities::level_entity_conversion::LevelEntityConversion;
use crate::entities::level_entity_sources::LevelEntitySources;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::level_decompile_context::LevelDecompileContext;
use crate::level_object_library::LevelObjectLibrary;
use crate::parts::level_map_settings::LevelMapSettings;
use crate::provenance::level_scene_file::LevelSceneFile;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_geometry::LevelSceneGeometry;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::provenance::level_scene_library_object::LevelSceneLibraryObject;
use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_scene_decompile::LevelSceneDecompile;
use crate::scene::level_scene_library_file::LevelSceneLibraryFile;
use crate::scene::level_scene_object_file::LevelSceneObjectFile;
use crate::scene::level_scene_sources::LevelSceneSources;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::scene::level_source_file::LevelSourceFile;
use crate::scene::steps::level_game_spawn::LevelGameSpawn;

/// Scene being decompiled, to which each step adds its tools, objects, inferences and findings.
pub(crate) struct LevelSceneDraft {
  pub(crate) context: LevelDecompileContext,
  pub(crate) level_options: EditableLevelOptions,
  /// Files the level options were read from.
  level_sources: Vec<&'static str>,
  tools: Vec<(EditableSceneTool, Vec<&'static str>)>,
  inferred: Vec<LevelSceneInference>,
  pub(crate) findings: Vec<LevelSceneFinding>,
  pub(crate) objects: Vec<LevelDecompiledObject>,
  /// Library objects the scene places or plants by reference, to copy beside its objects.
  pub(crate) library: Vec<LevelSceneLibraryFile>,
  /// Textures the objects need for the Build.
  pub(crate) textures: Vec<LevelSceneTextureFile>,
  pub(crate) geometry: Option<LevelSceneGeometry>,
  /// Record of the library objects the details plant.
  pub(crate) detail_objects: Vec<LevelSceneLibraryObject>,
  /// Identity of the level's AI map, if it has one.
  pub(crate) ai_map: Option<LevelAiIdentity>,
  /// Names of the entities replaced by objects, from which the Build exports them again.
  pub(crate) folded_entities: Vec<String>,
  /// Game spawn the entities come from, if one was given.
  pub(crate) game_spawn: Option<LevelGameSpawn>,
  /// Game material library, if one was given.
  pub(crate) game_materials: Option<LevelSourceFile>,
  /// Compiler shader library, if one was given.
  pub(crate) compiler_shaders: Option<LevelSourceFile>,
  /// Entities of `level.spawn`, from which the geometry step takes ladders and breakables and the game step the rest.
  pub(crate) spawn: Option<LevelSpawnFile>,
  /// Entities of `level_rs.spawn`.
  pub(crate) respawn: Option<LevelSpawnFile>,
  /// Settings of `level.ltx`, if the level has one.
  pub(crate) map: Option<LevelMapSettings>,
  /// Objects under the library roots; those that did not read become findings when the scene is finished.
  pub(crate) object_library: LevelObjectLibrary,
  /// Detail objects of the library, where the geometry step's walk already read them.
  pub(crate) detail_library: Option<LevelDetailLibrary>,
  /// Job of the decompile, whose cancelling stops the library walks.
  pub(crate) job: JobHandle,
}

impl LevelSceneDraft {
  /// Owner named in the scene's `[level_tag]`.
  pub(crate) const OWNER: &'static str = "xrf";

  /// Creates an empty scene with the inferences every decompiled scene makes.
  ///
  /// Every entity's name is reserved, so no generated name takes one.
  pub(crate) fn new(
    guid: EditableLevelGuid,
    name: &str,
    game_spawn: Option<LevelGameSpawn>,
    spawn: Option<LevelSpawnFile>,
    respawn: Option<LevelSpawnFile>,
    object_library: LevelObjectLibrary,
    job: JobHandle,
  ) -> Self {
    let mut context: LevelDecompileContext = LevelDecompileContext::new(guid);

    LevelEntityConversion::reserve_names(
      &LevelEntitySources {
        spawn: spawn.as_ref(),
        respawn: respawn.as_ref(),
        root: game_spawn
          .as_ref()
          .map(|root| root.objects.as_slice())
          .unwrap_or_default(),
        folded: &[],
      },
      &mut context,
    );

    Self {
      context,
      level_options: EditableLevelOptions::new(name, EditableLevelOptions::SINGLE_PLAYER),
      level_sources: Vec::new(),
      tools: Vec::new(),
      inferred: vec![
        LevelSceneInference::ObjectNames,
        LevelSceneInference::LevelOptions,
        LevelSceneInference::BuildParameters,
        LevelSceneInference::Camera,
      ],
      findings: Vec::new(),
      objects: Vec::new(),
      library: Vec::new(),
      textures: Vec::new(),
      geometry: None,
      detail_objects: Vec::new(),
      ai_map: None,
      folded_entities: Vec::new(),
      game_spawn,
      game_materials: None,
      compiler_shaders: None,
      spawn,
      respawn,
      map: None,
      object_library,
      detail_library: None,
      job,
    }
  }

  /// Records `inferences` when `condition` holds.
  pub(crate) fn infer_if(&mut self, condition: bool, inferences: &[LevelSceneInference]) {
    if condition {
      self.inferred.extend_from_slice(inferences);
    }
  }

  /// Adds a tool, and records which of `files` it came from.
  pub(crate) fn add(&mut self, tool: EditableSceneTool, files: &[&'static str], sources: &LevelSceneSources) {
    self.tools.push((tool, sources.get_held(files)));
  }

  /// Records that the level options came from `file`, if the level has it.
  pub(crate) fn add_level_source(&mut self, file: &'static str, sources: &LevelSceneSources) {
    if sources.holds(file) && !self.level_sources.contains(&file) {
      self.level_sources.push(file);
    }
  }

  /// Finishes the scene and its provenance, with the tools sorted by name and a sidecar for each object.
  pub(crate) fn finish(mut self, options: &LevelDecompileOptions, sources: &LevelSceneSources) -> LevelSceneDecompile {
    let objects: Vec<LevelSceneObjectFile> = std::mem::take(&mut self.objects)
      .into_iter()
      .map(|object| LevelSceneObjectFile {
        provenance: ObjectProvenance::new(object.decompile.inferred, object.decompile.tangents),
        reference: object.reference,
        object: object.decompile.object,
      })
      .collect();

    self
      .tools
      .sort_by(|(first, _), (second, _)| first.name.cmp(&second.name));
    self.findings.extend(self.object_library.list_findings());

    let files: Vec<LevelSceneFile> = std::iter::once(LevelSceneFile {
      written: format!("{}.{}", options.name, EditableLevelFile::EXTENSION),
      sources: self.level_sources.iter().map(|name| (*name).to_owned()).collect(),
    })
    .chain(self.tools.iter().map(|(tool, files)| LevelSceneFile {
      written: format!("{}/{}", options.name, tool.get_file_name(0)),
      sources: files.iter().map(|name| (*name).to_owned()).collect(),
    }))
    .collect();
    let level: EditableLevelFile = EditableLevelFile::new(
      &self.context.guid,
      &self.level_options,
      &EditableBuildParams {
        weld_distance: 0.0,
        ..EditableBuildParams::DEFAULT
      },
      &EditableLevelCamera::default(),
      Self::OWNER,
      0,
    );

    LevelSceneDecompile {
      scene: EditableLevelScene {
        level,
        tools: self.tools.into_iter().map(|(tool, _)| tool).collect(),
      },
      provenance: LevelSceneProvenance {
        sources: sources.get_recorded().to_vec(),
        files,
        inferred: self.inferred,
        findings: self.findings,
        game_spawn: self.game_spawn.map(|root| root.record),
        geometry: self.geometry,
        detail_objects: self.detail_objects,
        ai_map: self.ai_map,
        ..LevelSceneProvenance::new(options.name.clone())
      },
      objects,
      library: self.library,
      textures: self.textures,
    }
  }
}

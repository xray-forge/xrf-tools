use xrf_editable_level::{
  EditableBuildParams, EditableLevelCamera, EditableLevelFile, EditableLevelGuid, EditableLevelOptions,
  EditableLevelScene, EditableSceneTool,
};
use xrf_job::JobHandle;
use xrf_level::LevelAiIdentity;
use xrf_object_rawdata::ObjectProvenance;
use xrf_spawn::LevelSpawnFile;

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
use crate::provenance::level_scene_provenance::LevelSceneProvenance;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_scene_decompile::LevelSceneDecompile;
use crate::scene::level_scene_library_file::LevelSceneLibraryFile;
use crate::scene::level_scene_object_file::LevelSceneObjectFile;
use crate::scene::level_scene_sources::LevelSceneSources;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::scene::level_source_file::LevelSourceFile;
use crate::scene::steps::level_game_spawn::LevelGameSpawn;

/// A scene being decompiled, which each step adds its tools, objects, inferences and findings to.
pub(crate) struct LevelSceneDraft {
  pub(crate) context: LevelDecompileContext,
  pub(crate) level_options: EditableLevelOptions,
  /// The files the level options were read from, which the main file comes from.
  level_sources: Vec<&'static str>,
  tools: Vec<(EditableSceneTool, Vec<&'static str>)>,
  inferred: Vec<LevelSceneInference>,
  pub(crate) findings: Vec<LevelSceneFinding>,
  pub(crate) objects: Vec<LevelDecompiledObject>,
  /// The library objects the scene places by reference, copied beside the objects.
  pub(crate) library: Vec<LevelSceneLibraryFile>,
  /// The textures the objects need for the Build.
  pub(crate) textures: Vec<LevelSceneTextureFile>,
  pub(crate) geometry: Option<LevelSceneGeometry>,
  /// The identity of the level's AI map, where the directory holds one.
  pub(crate) ai_map: Option<LevelAiIdentity>,
  /// The names of the entities the objects stand for, which the Build exports again from them.
  pub(crate) folded_entities: Vec<String>,
  /// The game spawn the entities come from, where one was given.
  pub(crate) game_spawn: Option<LevelGameSpawn>,
  /// The game's libraries the geometry step dresses surfaces by, where they were given.
  pub(crate) game_materials: Option<LevelSourceFile>,
  pub(crate) compiler_shaders: Option<LevelSourceFile>,
  /// `level.spawn` and `level_rs.spawn`, read once before any step: the geometry step folds ladders and breakables
  /// from them, the game step decompiles their entities.
  pub(crate) spawn: Option<LevelSpawnFile>,
  pub(crate) respawn: Option<LevelSpawnFile>,
  /// What `level.ltx` says, where the directory holds one: the sectors' parts of the map and the game types.
  pub(crate) map: Option<LevelMapSettings>,
  /// The options' library roots, listed once; what they could not read is refused when the scene is finished.
  pub(crate) object_library: LevelObjectLibrary,
  /// The library's detail objects, compiled where the geometry step's walk read them, so the detail step need not read
  /// them again.
  pub(crate) detail_library: Option<LevelDetailLibrary>,
  /// The decompile's job, which the library walks stop on when it is cancelled.
  pub(crate) job: JobHandle,
}

impl LevelSceneDraft {
  /// The owner the scene's `[level_tag]` names.
  pub(crate) const OWNER: &'static str = "xrf";

  /// An empty scene of `guid` named `name`, with the inferences every decompiled scene makes.
  ///
  /// Every entity's name is reserved from the start, so no name a step generates takes one.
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

  /// Records `inferences` where a part holds what they were made for.
  pub(crate) fn infer_if(&mut self, condition: bool, inferences: &[LevelSceneInference]) {
    if condition {
      self.inferred.extend_from_slice(inferences);
    }
  }

  /// Adds a tool decompiled from those of `files` the directory held.
  pub(crate) fn add(&mut self, tool: EditableSceneTool, files: &[&'static str], sources: &LevelSceneSources) {
    self.tools.push((tool, sources.get_held(files)));
  }

  /// Records that the level options were read from `file`, where the directory held it.
  pub(crate) fn add_level_source(&mut self, file: &'static str, sources: &LevelSceneSources) {
    if sources.holds(file) && !self.level_sources.contains(&file) {
      self.level_sources.push(file);
    }
  }

  /// The scene and its provenance: its tools sorted by name, the main file of the level options the steps gave, and
  /// each object with its sidecar.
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
        ai_map: self.ai_map,
        ..LevelSceneProvenance::new(options.name.clone())
      },
      objects,
      library: self.library,
      textures: self.textures,
    }
  }
}

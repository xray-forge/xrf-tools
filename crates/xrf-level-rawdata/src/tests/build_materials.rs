use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use xrf_chunk::ChunkWriter;
use xrf_editable_level::{
  EditableBuildParams, EditableCustomObject, EditableLevelCamera, EditableLevelFile, EditableLevelOptions,
  EditableLevelScene, EditableObjectPart, EditableObjectTransform, EditableSceneObject,
};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{DirectorySource, FileSource, HostRelativePath, format_portable_path};
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_job::JobHandle;
use xrf_testing::GeneratedResources;

use crate::build::level_build::LevelBuild;
use crate::build::level_build_exporter::LevelBuildExporter;
use crate::build::level_build_impostor_limit::LevelBuildImpostorLimit;
use crate::build::level_build_report::LevelBuildReport;
use crate::build::level_build_request::LevelBuildRequest;
use crate::build::level_build_sources::LevelBuildSources;
use crate::tests::build::quad;
use crate::tests::fixtures::GUID;

fn scene_object(name: &str) -> EditableSceneObject {
  EditableSceneObject {
    object: EditableCustomObject::new(name, EditableObjectTransform::default()),
    reference: String::from("statics\\stol\\stol_4"),
    flags: 0,
  }
}

// A build cuts ladders and breakables out of placed objects by game material.
#[test]
fn refuses_to_build_a_scene_placing_objects_without_the_game_materials() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "no_materials"))?;
  let source: PathBuf = root.join("scenes").join("test_level.level");
  let destination: PathBuf = root.join("level");

  EditableLevelScene {
    level: EditableLevelFile::new(
      &GUID,
      &EditableLevelOptions::new("test_level", EditableLevelOptions::SINGLE_PLAYER),
      &EditableBuildParams::DEFAULT,
      &EditableLevelCamera::default(),
      "test",
      0,
    ),
    tools: vec![EditableObjectPart::new(GUID, vec![scene_object("own_0")]).to_scene_tool()?],
  }
  .write_to_path(&source)?;

  let error: String = LevelBuildExporter::build_to_directory(
    &LevelBuildRequest {
      source,
      destination: destination.clone(),
      ..LevelBuildRequest::default()
    },
    &JobHandle::inert(),
  )
  .expect_err("a scene of objects is refused without game materials")
  .to_string();

  assert!(error.contains("name the game materials"), "{error}");
  assert!(!destination.exists(), "a refusal writes nothing");

  Ok(())
}

#[test]
fn hands_the_compilers_files_to_the_check_before_writing_any() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "checked"))?;
  let source: PathBuf = root.join("scenes").join("test_level.level");
  let game_materials: PathBuf = root.join("gamemtl.xr");
  let destination: PathBuf = root.join("level");
  let mut writer: ChunkWriter = ChunkWriter::new();

  GameMtlFile::new(Vec::new(), Vec::new()).write(&mut writer)?;
  std::fs::write(&game_materials, writer.buffer)?;
  std::fs::create_dir_all(root.join("objects"))?;

  EditableLevelScene {
    level: EditableLevelFile::new(
      &GUID,
      &EditableLevelOptions::new("test_level", EditableLevelOptions::SINGLE_PLAYER),
      &EditableBuildParams::DEFAULT,
      &EditableLevelCamera::default(),
      "test",
      0,
    ),
    tools: Vec::new(),
  }
  .write_to_path(&source)?;

  let mut checked: Vec<&str> = Vec::new();
  let error: String = LevelBuildExporter::build_to_directory_checked(
    &LevelBuildRequest {
      source,
      destination: destination.clone(),
      game_materials: Some(game_materials),
      objects: vec![root.join("objects")],
      ..LevelBuildRequest::default()
    },
    &JobHandle::inert(),
    |export| {
      checked = export.get_file_names();

      Err(XrfError::invalid("refused by the check"))
    },
  )
  .expect_err("the check refuses the build")
  .to_string();

  assert!(error.contains("refused by the check"), "{error}");
  // A scene of nothing makes no details, AI map, occluders or impostors.
  assert_eq!(checked, ["build.prj", "level.ltx"]);
  assert!(!destination.exists(), "a refused check writes nothing");

  Ok(())
}

// Objects that keep the path of every file a build read through them.
struct RecordedObjects {
  objects: DirectorySource,
  reads: Mutex<BTreeSet<String>>,
}

impl FileSource for RecordedObjects {
  fn read(&self, path: &HostRelativePath) -> XrfResult<Option<Vec<u8>>> {
    self.reads.lock().unwrap().insert(format_portable_path(path));

    self.objects.read(path)
  }

  fn describe(&self) -> String {
    self.objects.describe()
  }
}

fn list_files(directory: &Path) -> XrfResult<BTreeMap<String, Vec<u8>>> {
  let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

  for entry in std::fs::read_dir(directory)? {
    let path: PathBuf = entry?.path();

    if path.is_dir() {
      for (name, bytes) in list_files(&path)? {
        files.insert(
          format!("{}/{name}", path.file_name().unwrap_or_default().to_string_lossy()),
          bytes,
        );
      }
    } else {
      files.insert(
        path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
        std::fs::read(&path)?,
      );
    }
  }

  Ok(files)
}

#[test]
fn builds_in_memory_the_files_a_directory_build_writes_reading_objects_only_through_their_source() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "in_memory"))?;
  let source: PathBuf = root.join("scenes").join("test_level.level");
  let game_materials: PathBuf = root.join("gamemtl.xr");
  let objects: PathBuf = root.join("objects");
  let destination: PathBuf = root.join("level");
  let library: GameMtlFile = GameMtlFile::new(vec![GameMtlMaterial::new(3, "materials\\stone")], Vec::new());
  let mut writer: ChunkWriter = ChunkWriter::new();

  library.write(&mut writer)?;
  std::fs::write(&game_materials, writer.buffer)?;
  std::fs::create_dir_all(objects.join("statics").join("stol"))?;
  quad("materials\\stone", 0)?.write_to_path(&objects.join("statics").join("stol").join("stol_4.object"))?;

  let scene: EditableLevelScene = EditableLevelScene {
    level: EditableLevelFile::new(
      &GUID,
      &EditableLevelOptions::new("test_level", EditableLevelOptions::SINGLE_PLAYER),
      &EditableBuildParams::DEFAULT,
      &EditableLevelCamera::default(),
      "test",
      0,
    ),
    tools: vec![EditableObjectPart::new(GUID, vec![scene_object("own_0")]).to_scene_tool()?],
  };

  scene.write_to_path(&source)?;

  let written: LevelBuildReport = LevelBuildExporter::build_to_directory(
    &LevelBuildRequest {
      source,
      destination: destination.clone(),
      game_materials: Some(game_materials),
      objects: vec![objects.clone()],
      ..LevelBuildRequest::default()
    },
    &JobHandle::inert(),
  )?;
  let recorded: RecordedObjects = RecordedObjects {
    objects: DirectorySource::new(vec![objects]),
    reads: Mutex::new(BTreeSet::new()),
  };
  let built: LevelBuild = LevelBuildExporter::build(
    &scene,
    &LevelBuildSources {
      objects: Some(&recorded),
      game_materials: &library,
      textures: None,
      shaders: None,
      impostor_limit: LevelBuildImpostorLimit::default(),
      held: None,
    },
  )?;

  assert_eq!(built.files, list_files(&destination)?);
  assert_eq!(built.stats, written.geometry);
  assert_eq!(built.findings, written.findings);
  assert_eq!(
    recorded.reads.into_inner().unwrap(),
    BTreeSet::from([String::from("statics/stol/stol_4.object")])
  );

  Ok(())
}

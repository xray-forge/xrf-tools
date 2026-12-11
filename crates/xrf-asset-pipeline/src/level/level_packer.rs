use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::TemporaryDirectory;
use xrf_gamemtl::GameMtlFile;
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelAiIdentity};
use xrf_level_compiler::{AiMapCovers, LevelCompileRequest, LevelCompileStep, LevelCompiler, RayBackend};
use xrf_level_rawdata::{
  LevelBuildDetails, LevelBuildExporter, LevelBuildInputs, LevelBuildReport, LevelBuildRequest, LevelSceneProvenance,
};
use xrf_shaders::ShaderCompilerFile;
use xrf_vfs::XrayLogicalPath;

use crate::compile::GamedataProfile;
use crate::level::level_output::LevelOutput;
use crate::level::level_paths::LevelPaths;
use crate::level::level_unpacker::LevelUnpacker;
use crate::level::packed_level::PackedLevel;
use crate::tree::AssetTree;

/// Packs a level's scene into the files the game loads: built and then compiled in a temporary directory, so the
/// gamedata takes only what a level is played with.
pub(crate) struct LevelPacker<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) profile: GamedataProfile,
  pub(crate) dxc: Option<&'a Path>,
  pub(crate) job: &'a JobHandle,
}

impl LevelPacker<'_> {
  /// What the build writes for the compile alone.
  const INTERMEDIATES: [&'static str; 4] = [
    BuildPrjFile::FILE_NAME,
    BuildAimapFile::FILE_NAME,
    BuildCformFile::FILE_NAME,
    LevelBuildDetails::FILE_NAME,
  ];

  const WORK_LABEL: &'static str = "xrf-level";

  /// Whether the file `name` of a level's directory is one only its compile reads.
  pub(crate) fn is_intermediate(name: &str) -> bool {
    Self::INTERMEDIATES.contains(&name)
  }

  /// The steps compiling a level, with details or an AI map where its scene holds them.
  pub(crate) fn get_steps(has_details: bool, has_ai_map: bool) -> Vec<LevelCompileStep> {
    LevelCompileStep::ALL
      .into_iter()
      .filter(|step| match step {
        LevelCompileStep::Geometry | LevelCompileStep::Light => true,
        LevelCompileStep::Details => has_details,
        LevelCompileStep::Ai => has_ai_map,
      })
      .collect()
  }

  /// What the scene of `level` gives.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree lacks a library the build needs, the scene does not build or compile, a file of the
  /// work directory cannot be written or read, or the job is cancelled.
  pub(crate) fn pack(&self, level: &XrayLogicalPath) -> XrfResult<PackedLevel> {
    let work: TemporaryDirectory = TemporaryDirectory::create(Self::WORK_LABEL)?;
    let directory: PathBuf = work.get_path().join(level.to_host_relative_path());
    let mut inputs: LevelBuildInputs = LevelBuildInputs::default();
    let build: LevelBuildReport = LevelBuildExporter::build_to_directory_checked(
      &LevelBuildRequest {
        source: self.get_file(&LevelPaths::get_scene(level)?)?.to_path_buf(),
        destination: directory.clone(),
        game_materials: Some(
          self
            .get_file(&XrayLogicalPath::new(GameMtlFile::FILE_NAME)?)?
            .to_path_buf(),
        ),
        textures: Some(self.source.get_root().join(LevelCompileRequest::TEXTURES_DIRECTORY)),
        ..LevelBuildRequest::default()
      },
      self.job,
      |export| {
        inputs = export.inputs.clone();

        Ok(())
      },
    )?;

    self.job.check_cancelled()?;
    LevelCompiler::compile(
      &LevelCompileRequest {
        level: directory.clone(),
        steps: Self::get_steps(
          directory.join(LevelBuildDetails::FILE_NAME).is_file(),
          directory.join(BuildAimapFile::FILE_NAME).is_file(),
        ),
        gamedata: self.source.get_root().to_path_buf(),
        textures: Vec::new(),
        is_forced: false,
        backend: RayBackend::Auto,
        dxc: self.dxc.map(Path::to_path_buf),
        gpu: None,
        ai_covers: AiMapCovers::Full,
        ai_identity: self.read_ai_identity(level)?,
        light_quality: self.profile.get_light_quality(),
      },
      self.job,
    )?;

    Ok(PackedLevel {
      outputs: Self::read_outputs(work.get_path(), level)?,
      reads: self.find_reads(&inputs)?,
      incomplete: build
        .findings
        .iter()
        .map(|finding| LevelUnpacker::to_refusal(level, finding))
        .collect(),
    })
  }

  /// Where the tree holds the file at `path`.
  fn get_file(&self, path: &XrayLogicalPath) -> XrfResult<&Path> {
    self
      .source
      .find(path)
      .ok_or_else(|| XrfError::not_found(format!("the rawdata holds no {path}, which a level is compiled with")))
  }

  /// The identity of the AI map the scene was decompiled from, where its sidecar says.
  fn read_ai_identity(&self, level: &XrayLogicalPath) -> XrfResult<Option<LevelAiIdentity>> {
    let path: XrayLogicalPath = LevelPaths::get_sidecar(level)?;

    match self.source.read(&path)? {
      Some(bytes) => Ok(LevelSceneProvenance::read_from_bytes(&bytes, &path.to_host_relative_path())?.ai_map),
      None => Ok(None),
    }
  }

  /// The files of the game that stand in the work directory `work`, where the gamedata is to hold them.
  fn read_outputs(work: &Path, level: &XrayLogicalPath) -> XrfResult<Vec<LevelOutput>> {
    let tree: AssetTree = AssetTree::open(work)?;
    let mut outputs: Vec<LevelOutput> = Vec::new();

    for path in tree.list_files() {
      if !Self::is_intermediate(&LevelPaths::get_name(level, path)?) {
        outputs.push(LevelOutput {
          path: path.clone(),
          bytes: tree.read_listed(path)?,
        });
      }
    }

    Ok(outputs)
  }

  /// The files of the tree a build of `inputs` and its compile read: the libraries, the objects and the textures, each
  /// where the tree holds it.
  fn find_reads(&self, inputs: &LevelBuildInputs) -> XrfResult<BTreeSet<XrayLogicalPath>> {
    let mut reads: BTreeSet<XrayLogicalPath> = BTreeSet::new();
    let libraries = [
      GameMtlFile::FILE_NAME,
      ShaderCompilerFile::FILE_NAME,
      LevelBuildRequest::SHADERS_FILE_NAME,
    ];
    let objects = inputs
      .objects
      .iter()
      .map(|reference| format!("{}\\{reference}.object", LevelBuildRequest::OBJECTS_DIRECTORY));
    let textures = inputs.textures.iter().flat_map(|name| {
      // The compilers look a texture up by its name to the first dot.
      let name: &str = name.split('.').next().unwrap_or_default();

      ["dds", "thm"].map(|extension| format!("{}\\{name}.{extension}", LevelCompileRequest::TEXTURES_DIRECTORY))
    });

    for path in libraries.into_iter().map(String::from).chain(objects).chain(textures) {
      let path: XrayLogicalPath = XrayLogicalPath::new(&path)?;

      if self.source.find(&path).is_some() {
        reads.insert(path);
      }
    }

    Ok(reads)
  }
}

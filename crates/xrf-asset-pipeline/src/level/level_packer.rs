use std::collections::BTreeMap;
use std::path::Path;

use xrf_editable_level::EditableLevelScene;
use xrf_error::{XrfError, XrfResult};
use xrf_gamemtl::GameMtlFile;
use xrf_job::JobHandle;
use xrf_level::{BuildAimapFile, BuildCformFile, BuildPrjFile, LevelAiIdentity};
use xrf_level_compiler::{
  LevelCompilation, LevelCompileSettings, LevelCompileSources, LevelCompileStep, LevelCompiler, RayBackend, RayTracing,
};
use xrf_level_rawdata::{
  LevelBuild, LevelBuildDetails, LevelBuildExporter, LevelBuildImpostorLimit, LevelBuildRequest, LevelBuildSources,
  LevelSceneProvenance,
};
use xrf_shaders::{ShaderCompilerFile, ShaderLibraryFile};
use xrf_vfs::XrayLogicalPath;

use crate::compile::GamedataProfile;
use crate::level::level_output::LevelOutput;
use crate::level::level_part::LevelPart;
use crate::level::level_paths::LevelPaths;
use crate::level::level_texture_source::LevelTextureSource;
use crate::level::level_unpacker::LevelUnpacker;
use crate::level::packed_level::PackedLevel;
use crate::tree::{AssetReads, AssetReadsBelow, AssetTree};

/// Packs a level's scene into the files the game loads, one part at a time ([`LevelPart`]): built and then compiled in
/// memory from the tree's files, each read kept on record, so the gamedata takes only what a level is played with and its
/// record every file it came from.
#[derive(Clone, Copy)]
pub(crate) struct LevelPacker<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) profile: GamedataProfile,
  pub(crate) dxc: Option<&'a Path>,
  pub(crate) job: &'a JobHandle,
}

impl LevelPacker<'_> {
  /// What traces the levels' rays: the GPU where one traces them, the CPU otherwise.
  pub(crate) fn get_tracing(&self) -> RayTracing<'_> {
    RayTracing {
      backend: RayBackend::Auto,
      dxc: self.dxc,
      gpu: None,
    }
  }

  /// What the build writes for the compile alone.
  const INTERMEDIATES: [&'static str; 4] = [
    BuildPrjFile::FILE_NAME,
    BuildAimapFile::FILE_NAME,
    BuildCformFile::FILE_NAME,
    LevelBuildDetails::FILE_NAME,
  ];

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

  /// The build of the scene of `level`: the level's files no step writes, and those the steps read handed on.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree lacks a library the build needs, the scene does not build, a file of the tree cannot
  /// be read, or the job is cancelled.
  pub(crate) fn build(&self, level: &XrayLogicalPath) -> XrfResult<PackedLevel> {
    let reads: AssetReads<'_> = AssetReads::new(self.source);
    let objects: AssetReadsBelow<'_, '_> = reads.below(LevelBuildRequest::OBJECTS_DIRECTORY);
    let textures: LevelTextureSource<'_, '_> = LevelTextureSource::new(&reads, level);
    let scene: EditableLevelScene = EditableLevelScene::read_from_path(&self.get_scene(level)?)?;
    let game_materials: GameMtlFile =
      GameMtlFile::read_from_bytes(Self::read_library(&reads, GameMtlFile::FILE_NAME)?)?;
    let shaders: Option<ShaderLibraryFile> = reads
      .read(&XrayLogicalPath::new(LevelBuildRequest::SHADERS_FILE_NAME)?)?
      .map(ShaderLibraryFile::read_from_bytes)
      .transpose()?;
    let LevelBuild { files, findings, .. } = LevelBuildExporter::build(
      &scene,
      &LevelBuildSources {
        objects: Some(&objects),
        game_materials: &game_materials,
        textures: Some(&textures),
        shaders: shaders.as_ref(),
        impostor_limit: LevelBuildImpostorLimit::default(),
        held: None,
      },
    )?;

    self.job.check_cancelled()?;

    let mut packed: PackedLevel = Self::pack(level, LevelPart::Build, files)?;

    packed.reads = reads.into_reads();
    packed.incomplete = findings
      .iter()
      .map(|finding| LevelUnpacker::to_refusal(level, finding))
      .collect();

    Ok(packed)
  }

  /// The steps of `part` of `level` run on `inputs`, the files the parts before it made by their names in the level's
  /// directory. `on_ray_model` takes `build.cform`'s bytes where the part makes it, long before the part ends.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree lacks `shaders_xrlc.xr` or a texture a step reads, a step fails, a file of the tree
  /// cannot be read, or the job is cancelled.
  pub(crate) fn compile(
    &self,
    level: &XrayLogicalPath,
    part: LevelPart,
    inputs: BTreeMap<String, Vec<u8>>,
    on_ray_model: impl FnMut(&[u8]),
  ) -> XrfResult<PackedLevel> {
    let reads: AssetReads<'_> = AssetReads::new(self.source);
    let textures: LevelTextureSource<'_, '_> = LevelTextureSource::new(&reads, level);
    let compiled: LevelCompilation = LevelCompiler::compile_sources(
      LevelCompileSources {
        level: level.to_string(),
        files: inputs,
        compiler_shaders: Some(Self::read_library(&reads, ShaderCompilerFile::FILE_NAME)?),
        textures: &textures,
      },
      &LevelCompileSettings {
        steps: part.get_steps(),
        tracing: self.get_tracing(),
        ai_covers: LevelPart::AI_COVERS,
        // Only the AI map is placed by it, so only that part reads the sidecar telling it.
        ai_identity: match part {
          LevelPart::Ai => Self::read_ai_identity(&reads, level)?,
          LevelPart::Build | LevelPart::Geometry | LevelPart::Details => None,
        },
        light_quality: self.profile.get_light_quality(),
      },
      self.job,
      on_ray_model,
    )?;
    let mut packed: PackedLevel = Self::pack(level, part, compiled.files)?;

    packed.reads = reads.into_reads();
    packed.steps = compiled.report.steps;

    Ok(packed)
  }

  /// The files `part` of `level` made, split into the gamedata's and those handed on; what neither takes is dropped.
  fn pack(level: &XrayLogicalPath, part: LevelPart, files: BTreeMap<String, Vec<u8>>) -> XrfResult<PackedLevel> {
    let mut packed: PackedLevel = PackedLevel {
      outputs: Vec::new(),
      handed: BTreeMap::new(),
      reads: BTreeMap::new(),
      incomplete: Vec::new(),
      steps: Vec::new(),
    };

    for (name, bytes) in files {
      if part.is_handed_on(&name) {
        packed.handed.insert(name, bytes);
      } else if !Self::is_intermediate(&name) {
        packed.outputs.push(LevelOutput {
          path: level.join(&name)?,
          bytes,
        });
      }
    }

    packed.outputs.sort_by(|first, second| first.path.cmp(&second.path));

    Ok(packed)
  }

  /// Where the tree holds the scene of `level`, which is the level's own and read whole by the unit.
  fn get_scene(&self, level: &XrayLogicalPath) -> XrfResult<&Path> {
    let path: XrayLogicalPath = LevelPaths::get_scene(level)?;

    self
      .source
      .find(&path)
      .ok_or_else(|| XrfError::not_found(format!("the rawdata holds no {path}, which a level is compiled with")))
  }

  /// The library `name` at the tree's root, which a level needs.
  fn read_library(reads: &AssetReads<'_>, name: &str) -> XrfResult<Vec<u8>> {
    reads
      .read(&XrayLogicalPath::new(name)?)?
      .ok_or_else(|| XrfError::not_found(format!("the rawdata holds no {name}, which a level is compiled with")))
  }

  /// The identity of the AI map the scene was decompiled from, where its sidecar says.
  fn read_ai_identity(reads: &AssetReads<'_>, level: &XrayLogicalPath) -> XrfResult<Option<LevelAiIdentity>> {
    let path: XrayLogicalPath = LevelPaths::get_sidecar(level)?;

    match reads.read(&path)? {
      Some(bytes) => Ok(LevelSceneProvenance::read_from_bytes(&bytes, &path.to_host_relative_path())?.ai_map),
      None => Ok(None),
    }
  }
}

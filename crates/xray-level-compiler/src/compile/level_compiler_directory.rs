use std::path::{Path, PathBuf};

use xray_level::{BuildPrjFile, LevelAiFile};
use xray_shaders::ShaderCompilerFile;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{DirectorySource, HostRelativePath, WrittenFiles, format_path};
use xrf_job::JobHandle;

use crate::ai::ai_step::AiStep;
use crate::compile::compiler_output::CompilerOutput;
use crate::compile::level_compilation::LevelCompilation;
use crate::compile::level_compile_plan::LevelCompilePlan;
use crate::compile::level_compile_report::LevelCompileReport;
use crate::compile::level_compile_request::LevelCompileRequest;
use crate::compile::level_compile_sources::LevelCompileSources;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compiler::LevelCompiler;
use crate::compile::prepared_level_compile::PreparedLevelCompile;
use crate::detail::detail_step::DetailStep;
use crate::geometry::level::geometry_step::GeometryStep;
use crate::input::compiler_texture::CompilerTexture;
use crate::ray::ray_tracing::RayTracing;

/// Compiles a level's directory in place, or together with the files of a build that is not written yet.
impl LevelCompiler {
  /// Runs the request's steps on its level's directory.
  ///
  /// Each step's files are written as it ends, so a later failure keeps them.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::prepare`] refuses, a file cannot be written, a step fails or the job is cancelled.
  pub fn compile(request: &LevelCompileRequest, job: &JobHandle) -> XrfResult<LevelCompileReport> {
    let compiled: LevelCompilation = Self::prepare(request, &BTreeMap::new(), &[])?.run_with(job, |step, files| {
      Self::write_files(&request.level, files, step == LevelCompileStep::Geometry)
    })?;

    Ok(compiled.report)
  }

  /// Checks and reads a compile of the level's directory as if a build had already written `built` into it.
  ///
  /// Files of `owned` that `built` lacks count as removed. Nothing is written: [`Self::write`] stores the result of the
  /// run.
  ///
  /// # Errors
  ///
  /// Returns an error when the light step lacks the geometry step, the level's directory has no name, a step's input,
  /// `shaders_xrlc.xr` or a texture's `.thm` is missing, an unforced request would overwrite a file, or a file cannot
  /// be read.
  pub fn prepare<'a>(
    request: &'a LevelCompileRequest,
    built: &BTreeMap<String, Vec<u8>>,
    owned: &[&str],
  ) -> XrfResult<PreparedLevelCompile<'a>> {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);
    let names: Vec<&str> = built.keys().map(String::as_str).collect();

    Self::check_files(request, &steps, &names, owned)?;

    let textures: DirectorySource = DirectorySource::new(request.get_textures_roots());
    let mut files: BTreeMap<String, Vec<u8>> = Self::read_level_files(request, &steps, built)?;

    files.extend(built.iter().map(|(name, bytes)| (name.clone(), bytes.clone())));

    let sources: LevelCompileSources<'_> = LevelCompileSources {
      level: format_path(&request.level).to_string(),
      files,
      compiler_shaders: Self::read_library(request, &steps)?,
      textures: &textures,
    };
    let tracing: RayTracing = request.create_tracing();
    let plan: LevelCompilePlan = Self::plan(&sources, &request.get_settings(&tracing))?;
    let implicit: Vec<String> = match &plan.project {
      Some(project) => Self::find_implicit(project, &plan.steps, &textures)?,
      None => Vec::new(),
    };

    Self::get_outputs(request, &plan.steps, &implicit).ensure_free(request.is_forced)?;

    let LevelCompileSources {
      files,
      compiler_shaders,
      ..
    } = sources;

    Ok(PreparedLevelCompile {
      request,
      files,
      compiler_shaders,
      textures,
      tracing,
      plan,
    })
  }

  /// Writes `compiled` into the request's level directory, removing surplus lightmap pages of an earlier compile, which
  /// the game would load.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written or a stale page cannot be removed.
  pub fn write(request: &LevelCompileRequest, compiled: &LevelCompilation) -> XrfResult {
    let geometry: bool = compiled
      .report
      .steps
      .iter()
      .any(|step| step.step == LevelCompileStep::Geometry);

    Self::write_files(&request.level, &compiled.files, geometry)
  }

  /// Runs the checks of [`Self::prepare`] that need no build: the steps, the directory's name, `shaders_xrlc.xr` and
  /// outputs already there, except implicit maps.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::prepare`] would refuse on these grounds.
  pub fn check_before_building(request: &LevelCompileRequest) -> XrfResult {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);

    Self::check_companions(&steps)?;
    Self::check_level_name(&request.level)?;

    if let Some(step) = steps.iter().find(|step| step.is_reading_library(request.ai_covers)) {
      Self::check_library(request, *step)?;
    }

    Self::get_outputs(request, &steps, &[]).ensure_free(request.is_forced)
  }

  /// Checks the steps, the level's directory name, `shaders_xrlc.xr` and every input.
  ///
  /// An input counts as present when it is in `built` or an earlier step writes it, and as missing when only `owned`
  /// lists it.
  fn check_files(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
    built: &[&str],
    owned: &[&str],
  ) -> XrfResult {
    Self::check_companions(steps)?;
    Self::check_level_name(&request.level)?;

    for step in steps {
      for input in step.get_inputs(request.ai_covers) {
        if Self::is_written_before(steps, *step, input) || built.contains(input) {
          continue;
        }

        if owned.contains(input) {
          return Err(XrfError::not_found(format!(
            "The {} step needs {}, which the build does not write",
            step.get_name(),
            input
          )));
        }

        if !request.level.join(input).is_file() {
          return Err(XrfError::not_found(format!(
            "The {} step needs {}, which {} does not hold",
            step.get_name(),
            input,
            format_path(&request.level)
          )));
        }
      }
    }

    match steps.iter().find(|step| step.is_reading_library(request.ai_covers)) {
      Some(step) => Self::check_library(request, *step),
      None => Ok(()),
    }
  }

  /// Checks that `level` ends in a directory name.
  fn check_level_name(level: &Path) -> XrfResult {
    level
      .file_name()
      .and_then(|name| name.to_str())
      .filter(|name| !name.is_empty())
      .map(|_| ())
      .ok_or_else(|| XrfError::invalid(format!("{} names no level directory", format_path(level))))
  }

  /// Checks that the game data has `shaders_xrlc.xr`, naming `step` in the error.
  fn check_library(request: &LevelCompileRequest, step: LevelCompileStep) -> XrfResult {
    let library: PathBuf = request.gamedata.join(ShaderCompilerFile::FILE_NAME);

    if library.is_file() {
      return Ok(());
    }

    Err(XrfError::not_found(format!(
      "The {} step needs {}, which is not there",
      step.get_name(),
      format_path(&library)
    )))
  }

  /// Returns the textures of `project` lit implicitly, or none when `steps` lack the geometry step that writes their
  /// maps.
  fn find_implicit(
    project: &BuildPrjFile,
    steps: &[LevelCompileStep],
    textures: &DirectorySource,
  ) -> XrfResult<Vec<String>> {
    if !steps.contains(&LevelCompileStep::Geometry) {
      return Ok(Vec::new());
    }

    Ok(
      CompilerTexture::resolve_all(project, textures)?
        .into_iter()
        .filter(|texture| texture.is_implicitly_lit)
        .map(|texture| texture.name)
        .collect(),
    )
  }

  /// Returns the files `steps` write in the level's directory, including the maps of the `implicit` textures.
  pub(crate) fn get_outputs(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
    implicit: &[String],
  ) -> WrittenFiles {
    let mut outputs: WrittenFiles = WrittenFiles::new(&request.level);

    if steps.contains(&LevelCompileStep::Geometry) {
      outputs = outputs
        .with_files(GeometryStep::OUTPUTS)
        .with_family(GeometryStep::LIGHTMAP_FAMILY);
    }

    for name in implicit
      .iter()
      .flat_map(|name| GeometryStep::get_implicit_textures(name))
    {
      outputs = outputs.with_file(&format!("{name}.dds"));
    }

    if steps.contains(&LevelCompileStep::Details) {
      outputs = outputs.with_file(DetailStep::OUTPUT);
    }

    if steps.contains(&LevelCompileStep::Ai) {
      outputs = outputs.with_file(AiStep::OUTPUT);
    }

    outputs
  }

  /// Reads the files `steps` need from the level's directory, except those in `built` or written by an earlier step.
  ///
  /// For the AI step it also reads an existing `level.ai`, whose identity the step keeps.
  fn read_level_files(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
    built: &BTreeMap<String, Vec<u8>>,
  ) -> XrfResult<BTreeMap<String, Vec<u8>>> {
    let mut names: BTreeSet<&str> = steps
      .iter()
      .flat_map(|step| {
        step
          .get_inputs(request.ai_covers)
          .iter()
          .filter(|input| !Self::is_written_before(steps, *step, input))
      })
      .copied()
      .collect();

    if steps.contains(&LevelCompileStep::Ai) {
      names.insert(LevelAiFile::FILE_NAME);
    }

    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in names.into_iter().filter(|name| !built.contains_key(*name)) {
      let path: PathBuf = request.level.join(name);

      if path.is_file() {
        let bytes: Vec<u8> = xrf_fs::read(&path)
          .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))?;

        files.insert(name.to_owned(), bytes);
      }
    }

    Ok(files)
  }

  /// Reads the game data's `shaders_xrlc.xr` when a step needs it.
  fn read_library(request: &LevelCompileRequest, steps: &[LevelCompileStep]) -> XrfResult<Option<Vec<u8>>> {
    if !steps.iter().any(|step| step.is_reading_library(request.ai_covers)) {
      return Ok(None);
    }

    let path: PathBuf = request.gamedata.join(ShaderCompilerFile::FILE_NAME);

    xrf_fs::read(&path)
      .map(Some)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))
  }

  /// Writes `files` into the directory `level`; when `geometry` is set, also removes surplus lightmap pages of an
  /// earlier compile, which the game would load.
  fn write_files(level: &Path, files: &BTreeMap<String, Vec<u8>>, geometry: bool) -> XrfResult {
    let mut paths: Vec<PathBuf> = Vec::with_capacity(files.len());

    for (name, bytes) in files {
      let path: PathBuf = level.join(HostRelativePath::new_file(name, "Compiled file")?);

      CompilerOutput::write(&path, bytes)?;
      paths.push(path);
    }

    if geometry {
      WrittenFiles::new(level)
        .with_family(GeometryStep::LIGHTMAP_FAMILY)
        .remove_stale(&paths)?;
    }

    Ok(())
  }
}

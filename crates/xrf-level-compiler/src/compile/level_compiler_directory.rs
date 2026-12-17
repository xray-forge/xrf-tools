use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{DirectorySource, HostRelativePath, WrittenFiles, format_path};
use xrf_job::JobHandle;
use xrf_level::{BuildPrjFile, LevelAiFile};
use xrf_shaders::ShaderCompilerFile;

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

/// A compile of a level's directory: its files read, the compile run on them ([`LevelCompiler::compile_sources`]'s
/// steps) and the files written beside them. A job building the level first hands its files over in memory
/// ([`LevelCompiler::prepare`]), so nothing is written before every check has passed.
impl LevelCompiler {
  /// Runs the request's steps on its level's directory, each step's files written as it ends, so a later step's
  /// failure keeps what an earlier one wrote.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::prepare`] refuses; later, when a file does not write, a step fails or the job is
  /// cancelled.
  pub fn compile(request: &LevelCompileRequest, job: &JobHandle) -> XrfResult<LevelCompileReport> {
    let compiled: LevelCompilation = Self::prepare(request, &BTreeMap::new(), &[])?.run_with(job, |step, files| {
      Self::write_files(&request.level, files, step == LevelCompileStep::Geometry)
    })?;

    Ok(compiled.report)
  }

  /// Checks and reads the compile of the request's level directory as it would stand once a build wrote `built` into
  /// it, removing the rest of `owned`, the files it may write; nothing is written. A job building the level hands its
  /// files over in memory, and writes them with [`Self::write`]'s once the compile has run.
  ///
  /// # Errors
  ///
  /// Returns an error when the light step is asked for without the geometry step, the level's directory has no name, a
  /// step's input is neither in `built` nor the directory (or is one of `owned` the build does not write),
  /// `shaders_xrlc.xr` is missing, a texture lacks its `.thm` where a step reads textures, an unforced request would
  /// overwrite a file, or a file does not read.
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

  /// Writes `compiled`, a run of [`Self::prepare`]'s, into the request's level directory, removing the lightmap pages
  /// an earlier compile baked beyond this one's, which the game would load.
  ///
  /// # Errors
  ///
  /// Returns an error when a file does not write or a stale page is not removed.
  pub fn write(request: &LevelCompileRequest, compiled: &LevelCompilation) -> XrfResult {
    let geometry: bool = compiled
      .report
      .steps
      .iter()
      .any(|step| step.step == LevelCompileStep::Geometry);

    Self::write_files(&request.level, &compiled.files, geometry)
  }

  /// The quick checks of [`Self::prepare`] for a job that builds the level first, before the scene is read: the steps
  /// run together, the directory is named, `shaders_xrlc.xr` is there where a step reads it, and, unforced, no file a
  /// step writes is there yet. The rest wait for the build.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::prepare`] would refuse on these grounds.
  pub fn check_before_building(request: &LevelCompileRequest) -> XrfResult {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);

    Self::check_companions(&steps)?;
    Self::check_level_name(&request.level)?;

    if let Some(step) = steps.iter().find(|step| step.is_reading_library(request.ai_covers)) {
      Self::check_library(request, *step)?;
    }

    Self::get_outputs(request, &steps, &[]).ensure_free(request.is_forced)
  }

  /// Whether `steps` can run together, the level's directory is named, every input is there (those `built` or written
  /// by an earlier step taken as there, the rest of `owned` as gone), and the game data holds `shaders_xrlc.xr` where
  /// a step reads it.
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

  /// Whether `level` ends in a directory name, which the level is known by.
  fn check_level_name(level: &Path) -> XrfResult {
    level
      .file_name()
      .and_then(|name| name.to_str())
      .filter(|name| !name.is_empty())
      .map(|_| ())
      .ok_or_else(|| XrfError::invalid(format!("{} names no level directory", format_path(level))))
  }

  /// Whether the game data holds `shaders_xrlc.xr`, `step` being the one the error names.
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

  /// The textures of `project` a compile of `steps` lights by maps of its own, which the geometry step writes: baked
  /// with the light step, neutral without it.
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

  /// The files `steps` write in the level's directory, the `implicit` textures' maps among them.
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

  /// The files of the level's directory `steps` read, no earlier step writes and `built` lacks, and a `level.ai` whose
  /// identity the AI step keeps, where there.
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

  /// The game data's `shaders_xrlc.xr`, where a step of `steps` reads it.
  fn read_library(request: &LevelCompileRequest, steps: &[LevelCompileStep]) -> XrfResult<Option<Vec<u8>>> {
    if !steps.iter().any(|step| step.is_reading_library(request.ai_covers)) {
      return Ok(None);
    }

    let path: PathBuf = request.gamedata.join(ShaderCompilerFile::FILE_NAME);

    xrf_fs::read(&path)
      .map(Some)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))
  }

  /// Writes `files` into the level's directory `level`; where they hold the `geometry` step's, removes the lightmap
  /// pages an earlier compile baked beyond this one's, which the game would load.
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

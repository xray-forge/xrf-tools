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
use crate::compile::level_compile_settings::LevelCompileSettings;
use crate::compile::level_compile_sources::LevelCompileSources;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compiler::LevelCompiler;
use crate::detail::detail_step::DetailStep;
use crate::geometry::level::geometry_step::GeometryStep;
use crate::input::compiler_texture::CompilerTexture;

/// A compile of a level's directory: its files read, the compile run on them ([`LevelCompiler::compile_sources`]'s
/// steps) and each step's files written beside them as the step ends, so a later step's failure keeps what an earlier
/// one wrote.
impl LevelCompiler {
  /// Runs the request's steps on its level's directory.
  ///
  /// # Errors
  ///
  /// Returns an error before any step runs when the light step is asked for without the geometry step, the level's
  /// directory has no name, a step's input or `shaders_xrlc.xr` is missing, a texture lacks its `.thm` where a step
  /// reads textures, or an unforced request would overwrite a file; later, when a file does not read or write, a step
  /// fails or the job is cancelled.
  pub fn compile(request: &LevelCompileRequest, job: &JobHandle) -> XrfResult<LevelCompileReport> {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);

    Self::check_files(request, &steps, &[], &[])?;

    let textures: DirectorySource = DirectorySource::new(request.get_textures_roots());
    let sources: LevelCompileSources<'_> = LevelCompileSources {
      level: format_path(&request.level).to_string(),
      files: Self::read_level_files(request, &steps)?,
      compiler_shaders: Self::read_library(request, &steps)?,
      textures: &textures,
    };
    let settings: LevelCompileSettings<'_> = request.get_settings();
    let plan: LevelCompilePlan = Self::plan(&sources, &settings)?;
    let implicit: Vec<String> = match &plan.project {
      Some(project) => Self::find_implicit(project, &plan.steps, &textures)?,
      None => Vec::new(),
    };

    Self::get_outputs(request, &plan.steps, &implicit).ensure_free(request.is_forced)?;

    let compiled: LevelCompilation = Self::run(plan, sources, &settings, job, |step, files| {
      Self::write_step(&request.level, step, files)
    })?;

    Ok(compiled.report)
  }

  /// The checks of [`Self::compile`] for a job that may write `built` into the level's directory first, before it knows
  /// which: each of `built` taken as there, and the textures unchecked since `build.prj` is not yet made. A quick
  /// refusal before the build's work; [`Self::check_build`] follows once the build is made.
  ///
  /// # Errors
  ///
  /// Returns an error where the compile would refuse, the textures aside.
  pub fn check_before_writing(request: &LevelCompileRequest, built: &[&str]) -> XrfResult {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);

    Self::check_files(request, &steps, built, built)?;
    Self::get_outputs(request, &steps, &[]).ensure_free(request.is_forced)
  }

  /// The checks of [`Self::compile`] for a build made but not yet written into the level's directory: `project` its
  /// `build.prj`, `written` the files it writes, and the rest of `owned`, the files it may write, gone once it has, as
  /// a build removes or refuses its own files it does not write.
  ///
  /// # Errors
  ///
  /// Returns an error where the compile would refuse once the build is written.
  pub fn check_build(
    request: &LevelCompileRequest,
    project: &BuildPrjFile,
    written: &[&str],
    owned: &[&str],
  ) -> XrfResult {
    let steps: Vec<LevelCompileStep> = Self::get_steps(&request.steps);

    Self::check_files(request, &steps, written, owned)?;
    Self::check_textures_and_outputs(request, &steps, project)
  }

  /// Whether every texture of `project`, the level's `build.prj`, has the `.thm` the compilers assert on, where a step
  /// reads textures; and, unforced, no file a step writes is already there.
  pub(crate) fn check_textures_and_outputs(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
    project: &BuildPrjFile,
  ) -> XrfResult {
    let mut implicit: Vec<String> = Vec::new();

    if steps.iter().any(|step| step.is_reading_textures(request.ai_covers)) {
      let textures: DirectorySource = DirectorySource::new(request.get_textures_roots());

      Self::check_textures(project, &textures)?;
      implicit = Self::find_implicit(project, steps, &textures)?;
    }

    Self::get_outputs(request, steps, &implicit).ensure_free(request.is_forced)
  }

  /// Whether `steps` can run together, the level's directory is named, every input is there (those `written` first or
  /// by an earlier step taken as there, the rest of `owned` as missing), and the game data holds `shaders_xrlc.xr`
  /// where a step reads it.
  fn check_files(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
    written: &[&str],
    owned: &[&str],
  ) -> XrfResult {
    Self::check_companions(steps)?;
    Self::check_level_name(&request.level)?;

    for step in steps {
      for input in step.get_inputs(request.ai_covers) {
        if Self::is_written_before(steps, *step, input) || written.contains(input) {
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

  /// The files of the level's directory `steps` read and no earlier step writes, and a `level.ai` whose identity the AI
  /// step keeps, where there.
  fn read_level_files(
    request: &LevelCompileRequest,
    steps: &[LevelCompileStep],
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

    for name in names {
      let path: PathBuf = request.level.join(name);

      if path.is_file() {
        let bytes: Vec<u8> = std::fs::read(&path)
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

    std::fs::read(&path)
      .map(Some)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(&path)), error.kind()))
  }

  /// Writes the files `step` wrote into the level's directory `level`; after the geometry step, removes the lightmap
  /// pages an earlier compile baked beyond this one's, which the game would load.
  fn write_step(level: &Path, step: LevelCompileStep, files: &BTreeMap<String, Vec<u8>>) -> XrfResult {
    let mut paths: Vec<PathBuf> = Vec::with_capacity(files.len());

    for (name, bytes) in files {
      let path: PathBuf = level.join(HostRelativePath::new_file(name, "Compiled file")?);

      CompilerOutput::write(&path, bytes)?;
      paths.push(path);
    }

    if step == LevelCompileStep::Geometry {
      WrittenFiles::new(level)
        .with_family(GeometryStep::LIGHTMAP_FAMILY)
        .remove_stale(&paths)?;
    }

    Ok(())
  }
}

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_fs::{DirectorySource, format_path};
use xrf_job::JobHandle;

use crate::compile::level_compilation::LevelCompilation;
use crate::compile::level_compile_plan::LevelCompilePlan;
use crate::compile::level_compile_request::LevelCompileRequest;
use crate::compile::level_compile_sources::LevelCompileSources;
use crate::compile::level_compile_step::LevelCompileStep;
use crate::compile::level_compiler::LevelCompiler;
use crate::ray::ray_tracing::RayTracing;

/// Checked compile of a level's directory with its files read ([`LevelCompiler::prepare`]).
pub struct PreparedLevelCompile<'a> {
  pub(crate) request: &'a LevelCompileRequest,
  pub(crate) files: BTreeMap<String, Vec<u8>>,
  pub(crate) compiler_shaders: Option<Vec<u8>>,
  pub(crate) textures: DirectorySource,
  pub(crate) tracing: RayTracing,
  pub(crate) plan: LevelCompilePlan,
}

impl PreparedLevelCompile<'_> {
  /// Runs the compile without writing anything; [`LevelCompiler::write`] stores its files.
  ///
  /// # Errors
  ///
  /// Returns an error when `shaders_xrlc.xr` cannot be read, a step fails or the job is cancelled.
  pub fn run(self, job: &JobHandle) -> XrfResult<LevelCompilation> {
    self.run_with(job, |_, _| Ok(()))
  }

  /// Runs the compile, passing each step's files to `on_step` once it has run.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::run`] would, or `on_step` fails.
  pub(crate) fn run_with(
    self,
    job: &JobHandle,
    on_step: impl FnMut(LevelCompileStep, &BTreeMap<String, Vec<u8>>) -> XrfResult,
  ) -> XrfResult<LevelCompilation> {
    let Self {
      request,
      files,
      compiler_shaders,
      textures,
      tracing,
      plan,
    } = self;

    LevelCompiler::run(
      plan,
      LevelCompileSources {
        level: format_path(&request.level).to_string(),
        files,
        compiler_shaders,
        textures: &textures,
      },
      &request.get_settings(&tracing),
      job,
      |_| (),
      on_step,
    )
  }
}

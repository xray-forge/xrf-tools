use std::collections::BTreeMap;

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

/// A compile of a level's directory checked and read, every refusal behind it, ready to run
/// ([`LevelCompiler::prepare`]).
pub struct PreparedLevelCompile<'a> {
  pub(crate) request: &'a LevelCompileRequest,
  pub(crate) files: BTreeMap<String, Vec<u8>>,
  pub(crate) compiler_shaders: Option<Vec<u8>>,
  pub(crate) textures: DirectorySource,
  pub(crate) tracing: RayTracing,
  pub(crate) plan: LevelCompilePlan,
}

impl PreparedLevelCompile<'_> {
  /// Runs the compile, writing nothing: [`LevelCompiler::write`] puts its files in the level's directory.
  ///
  /// # Errors
  ///
  /// Returns an error when `shaders_xrlc.xr` does not read, a step fails or the job is cancelled.
  pub fn run(self, job: &JobHandle) -> XrfResult<LevelCompilation> {
    self.run_with(job, |_, _| Ok(()))
  }

  /// [`Self::run`], handing each step's files to `on_step` once it has run.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::run`] does, or `on_step` does.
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

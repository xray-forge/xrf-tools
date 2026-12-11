use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};
use xrf_level_compiler::{
  LevelCompilation, LevelCompileReport, LevelCompileRequest, LevelCompiler, PreparedLevelCompile,
};
use xrf_level_rawdata::{LevelBuild, LevelBuildExport, LevelBuildExporter, LevelBuildReport, LevelBuildRequest};

use crate::rawdata::level_build_result::LevelBuildResult;

/// A build and an optional compile of its output, run as one job.
#[derive(Debug)]
pub(crate) struct LevelBuildRun {
  pub(crate) build: LevelBuildRequest,
  /// None to build alone.
  pub(crate) compile: Option<LevelCompileRequest>,
}

impl LevelBuildRun {
  /// The run of `build` and `compile`, the compile pointed at the build's directory, forced when the build is, and
  /// tracing on D3D12 with `dxc` when given. Unset defaults resolve as the CLI's do.
  pub(crate) fn new(build: LevelBuildRequest, compile: Option<LevelCompileRequest>, dxc: Option<PathBuf>) -> Self {
    let compile: Option<LevelCompileRequest> = compile.map(|compile| LevelCompileRequest {
      level: build.destination.clone(),
      is_forced: build.is_forced,
      dxc,
      ..compile
    });

    Self { build, compile }
  }

  /// Run the build, then the compile, on the job's thread, both in memory: the directory is written once the compile
  /// has run. The compile's quick checks run before the scene is read, the rest on the build made, so a refusal writes
  /// nothing. A compile that fails or is cancelled once running leaves the build written, its report kept on a cancel.
  ///
  /// # Errors
  ///
  /// Returns an error when a compile is asked of a build naming no game materials (it writes no build project), or
  /// when the build or the compile refuses or fails, or a file does not write.
  pub(crate) fn run(&self, job: &JobHandle) -> XrfResult<LevelBuildResult> {
    if let Some(compile) = &self.compile {
      if self.build.game_materials.is_none() {
        return Err(XrfError::invalid(
          "A compile reads the build project, which the build writes only from the game materials; name them",
        ));
      }

      LevelCompiler::check_before_building(compile)?;
    }

    let built: LevelBuild = match LevelBuildExporter::build_request(&self.build, job) {
      Ok(built) => built,
      Err(_) if job.is_cancelled() => return Ok(Self::cancelled(None)),
      Err(error) => return Err(error),
    };
    let Some(compile) = &self.compile else {
      if job.is_cancelled() {
        return Ok(Self::cancelled(None));
      }

      return Ok(Self::completed(LevelBuildExporter::write(&self.build, &built)?, None));
    };
    let prepared: PreparedLevelCompile<'_> =
      LevelCompiler::prepare(compile, &built.files, &LevelBuildExport::FILE_NAMES)?;
    let compiled: XrfResult<LevelCompilation> = prepared.run(job);
    let report: LevelBuildReport = LevelBuildExporter::write(&self.build, &built)?;

    match compiled {
      Ok(compiled) => {
        LevelCompiler::write(compile, &compiled)?;

        Ok(Self::completed(report, Some(compiled.report)))
      }
      Err(_) if job.is_cancelled() => Ok(Self::cancelled(Some(report))),
      Err(error) => Err(XrfError::invalid(format!(
        "The level was built into {}, writing {}, then its compile stopped: {error}",
        report.destination,
        report
          .files
          .iter()
          .map(|file| file.name.as_str())
          .collect::<Vec<_>>()
          .join(", ")
      ))),
    }
  }

  fn completed(report: LevelBuildReport, compile: Option<LevelCompileReport>) -> LevelBuildResult {
    LevelBuildResult {
      outcome: JobOutcome::Completed,
      report: Some(report),
      compile,
    }
  }

  fn cancelled(report: Option<LevelBuildReport>) -> LevelBuildResult {
    LevelBuildResult {
      outcome: JobOutcome::Cancelled,
      report,
      compile: None,
    }
  }
}

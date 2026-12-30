use std::path::PathBuf;

use xray_level_compiler::{
  LevelCompilation, LevelCompileReport, LevelCompileRequest, LevelCompiler, PreparedLevelCompile,
};
use xray_level_rawdata::{LevelBuild, LevelBuildExport, LevelBuildExporter, LevelBuildReport, LevelBuildRequest};
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};

use crate::rawdata::level_build_result::LevelBuildResult;

/// Build of a scene and an optional compile of its output, run as one job.
#[derive(Debug)]
pub(crate) struct LevelBuildRun {
  pub(crate) build: LevelBuildRequest,
  /// Compile of the built level; `None` to build only.
  pub(crate) compile: Option<LevelCompileRequest>,
}

impl LevelBuildRun {
  /// Creates a run whose compile, when given, reads the build's directory, is forced when the build is, and traces on
  /// D3D12 with `dxc` when given. Unset defaults resolve as the CLI's do.
  pub(crate) fn new(build: LevelBuildRequest, compile: Option<LevelCompileRequest>, dxc: Option<PathBuf>) -> Self {
    let compile: Option<LevelCompileRequest> = compile.map(|compile| LevelCompileRequest {
      level: build.destination.clone(),
      is_forced: build.is_forced,
      dxc,
      ..compile
    });

    Self { build, compile }
  }

  /// Runs the build and then the compile on the job's thread, both in memory, and writes the directory afterwards.
  ///
  /// The compile's quick checks run before the scene is read and the rest after the build, so a refusal writes nothing.
  /// A compile that fails or is cancelled while running still leaves the build written; a cancel also returns the
  /// build's report.
  ///
  /// # Errors
  ///
  /// Returns an error when a compile is requested without game materials (the build then writes no build project), when
  /// the build or the compile fails, or when a file cannot be written.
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

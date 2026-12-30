use std::path::PathBuf;

use serde::Serialize;
use xray_asset_pipeline::{GamedataCompileOptions, GamedataCompileResult, GamedataCompiler};
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};

use crate::request::GamedataCompileRequest;

/// Outcome of a compile, with its result when it completed. A cancelled compile leaves the gamedata unchanged.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileSummary {
  pub outcome: JobOutcome,
  pub result: Option<GamedataCompileResult>,
}

impl GamedataCompileSummary {
  /// Compiles the rawdata of `request` into its gamedata under `job`, as `xrf-cli xray-gamedata compile` does.
  ///
  /// The compile record names `tool`, and level rays are traced with `dxc` when given. A cancel returns a cancelled
  /// summary rather than an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the rawdata cannot be compiled into the gamedata.
  pub(crate) fn run(
    request: GamedataCompileRequest,
    tool: String,
    dxc: Option<PathBuf>,
    job: &JobHandle,
  ) -> XrfResult<Self> {
    let options: GamedataCompileOptions = GamedataCompileOptions {
      job: job.clone(),
      tool,
      profile: request.profile,
      targets: request.targets,
      clean: request.is_clean,
      check: false,
      dxc,
    };

    match GamedataCompiler::compile_opt(&request.rawdata, &request.gamedata, &options) {
      Ok(result) => Ok(Self {
        outcome: JobOutcome::Completed,
        result: Some(result),
      }),
      Err(XrfError::Cancelled { .. }) => Ok(Self {
        outcome: JobOutcome::Cancelled,
        result: None,
      }),
      Err(error) => Err(error),
    }
  }
}

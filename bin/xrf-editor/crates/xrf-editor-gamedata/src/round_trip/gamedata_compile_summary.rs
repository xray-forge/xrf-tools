use std::path::PathBuf;

use serde::Serialize;
use xrf_asset_pipeline::{GamedataCompileOptions, GamedataCompileResult, GamedataCompiler};
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};

use crate::request::GamedataCompileRequest;

/// How a compile ended: what it wrote where it finished, nothing where it was stopped first, the gamedata left as it
/// was.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileSummary {
  pub outcome: JobOutcome,
  pub result: Option<GamedataCompileResult>,
}

impl GamedataCompileSummary {
  /// Compiles the rawdata `request` names into its gamedata under `job`, as `gamedata compile` does, the record naming
  /// `tool` and a level's rays traced with `dxc` where given: a cancel answers a stopped run rather than an error.
  ///
  /// # Errors
  ///
  /// Returns why the rawdata could not be compiled into the gamedata.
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

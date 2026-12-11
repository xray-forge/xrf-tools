use serde::Serialize;
use xrf_asset_pipeline::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};
use xrf_vfs::{XraySearch, XraySearchPlan};

use crate::request::GamedataDecompileRequest;

/// How a decompile ended: what it wrote where it finished, nothing where it was stopped first.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDecompileSummary {
  pub outcome: JobOutcome,
  pub result: Option<GamedataDecompileResult>,
}

impl GamedataDecompileSummary {
  /// Decompiles the gamedata `request` names into its rawdata under `job`, as `gamedata decompile` does, the record
  /// naming `tool`: a cancel answers a stopped run rather than an error.
  ///
  /// # Errors
  ///
  /// Returns why the gamedata could not be read or the rawdata written.
  pub(crate) fn run(request: &GamedataDecompileRequest, tool: String, job: &JobHandle) -> XrfResult<Self> {
    let decompile = || -> XrfResult<GamedataDecompileResult> {
      let gamedata: XraySearch = XraySearchPlan::new().with_root("gamedata", &request.gamedata)?.open()?;

      GamedataDecompiler::decompile_opt(
        &gamedata,
        &request.rawdata,
        &GamedataDecompileOptions {
          job: job.clone(),
          tool,
          ..GamedataDecompileOptions::default()
        },
      )
    };

    match decompile() {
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

use serde::Serialize;
use xray_asset_pipeline::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome};
use xrf_vfs::{XraySearch, XraySearchPlan};

use crate::request::GamedataDecompileRequest;

/// Outcome of a decompile, with its result when it completed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDecompileSummary {
  pub outcome: JobOutcome,
  pub result: Option<GamedataDecompileResult>,
}

impl GamedataDecompileSummary {
  /// Decompiles the gamedata of `request` into its rawdata under `job`, as `xrf-cli xray-gamedata decompile` does.
  ///
  /// The decompile record names `tool`. A cancel returns a cancelled summary rather than an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the gamedata cannot be read or the rawdata cannot be written.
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

use serde::Serialize;
use xrf_ltx_project::LtxProjectFormatResult;

/// Report of `ltx format`: the formatter's result and the archived configs it declined.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LtxFormatReport<'a> {
  #[serde(flatten)]
  result: &'a LtxProjectFormatResult,
  declined: &'a [String],
}

impl<'a> LtxFormatReport<'a> {
  /// Creates the report from the formatter's `result` and the `declined` configs.
  pub(crate) fn new(result: &'a LtxProjectFormatResult, declined: &'a [String]) -> Self {
    Self { result, declined }
  }
}

use serde::Serialize;

/// Level whose map could not be drawn, and why.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FailedLevelMap {
  pub level: String,
  pub reason: String,
}

use serde::{Serialize, Serializer};
use xrf_error::XrfError;

/// Level whose map could not be drawn, and why.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FailedLevelMap {
  pub level: String,
  #[serde(rename = "reason", serialize_with = "FailedLevelMap::write_reason")]
  pub error: XrfError,
}

impl FailedLevelMap {
  fn write_reason<S: Serializer>(error: &XrfError, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(error)
  }
}

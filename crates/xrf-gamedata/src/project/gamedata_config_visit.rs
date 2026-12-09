use std::path::PathBuf;

use xrf_error::XrfResult;

/// What a check made of one config: the path a finding reports it at, and the check's answer or why the config would
/// not resolve.
pub(crate) struct GamedataConfigVisit<R> {
  pub(crate) path: PathBuf,
  pub(crate) outcome: XrfResult<R>,
}

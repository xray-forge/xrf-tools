use std::path::PathBuf;

use xrf_error::XrfResult;

/// Result of visiting one config: the path to report it at, and the visitor's result or the resolution error.
pub(crate) struct GamedataConfigVisit<R> {
  pub(crate) path: PathBuf,
  pub(crate) outcome: XrfResult<R>,
}

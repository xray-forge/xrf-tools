use xrf_error::XrfResult;

use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;

/// Verification check over a gamedata project.
pub(crate) trait GamedataCheck<'a> {
  type Result: GamedataCheckResult;

  fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self;

  /// Runs the check over the project. Asset defects go into the result.
  ///
  /// # Errors
  ///
  /// Returns a cancellation error when the job is stopped, or an error when the check cannot be performed at all.
  fn verify(&self) -> XrfResult<Self::Result>;
}

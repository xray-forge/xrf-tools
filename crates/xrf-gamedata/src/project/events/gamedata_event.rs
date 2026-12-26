use std::path::Path;

use crate::project::gamedata_verification_check_report::GamedataVerificationCheckReport;
use crate::project::gamedata_verification_type::GamedataVerificationType;

/// Event of a gamedata verification: its start, and each finished check, in the order the checks were selected.
#[derive(Clone, Copy, Debug)]
pub enum GamedataEvent<'e> {
  /// The run is about to verify the project at `root`, running `checks` after the two that always run.
  Started {
    root: &'e Path,
    checks: &'e [GamedataVerificationType],
  },
  /// One check finished, with its report.
  CheckFinished {
    report: &'e GamedataVerificationCheckReport,
  },
}

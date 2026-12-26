use xrf_output::OutputOptions;

use crate::report::ReportDestination;

/// Human output and report destination selected for one run.
pub struct ReportingOptions {
  pub destination: ReportDestination,
  pub output: OutputOptions,
}

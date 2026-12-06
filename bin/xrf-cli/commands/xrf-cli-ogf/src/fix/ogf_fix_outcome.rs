use crate::fix::ogf_fix_file_report::OgfFixFileReport;
use crate::fix::ogf_fix_finding_report::OgfFixFindingReport;

/// How one visual came out of the run.
pub(crate) enum OgfFixOutcome {
  Unchanged,
  Normalized(OgfFixFileReport),
  Failed(OgfFixFindingReport),
}

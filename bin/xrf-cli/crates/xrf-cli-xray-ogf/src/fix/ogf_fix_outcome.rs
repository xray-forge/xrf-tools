use crate::fix::ogf_fix_file_report::OgfFixFileReport;
use crate::fix::ogf_fix_finding_report::OgfFixFindingReport;

/// Outcome of fixing one visual.
pub(crate) enum OgfFixOutcome {
  Unchanged,
  Normalized(OgfFixFileReport),
  Failed(OgfFixFindingReport),
}

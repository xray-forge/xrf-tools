use crate::feature::tracing::reflections::reflections_recorded::ReflectionsRecorded;
use crate::feature::tracing::rtgi::rtgi_output::RtgiOutput;
use crate::feature::weather::wet::wet_targets::WetTargets;

/// Inputs of DLSS ray reconstruction's guides beside the G-buffer: the wetting's outputs, the reflections and the
/// indirect light. The last two are present when traced, for their rays' hit distances.
#[derive(Clone, Copy)]
pub(crate) struct RayGuideInputs {
  pub wet: WetTargets,
  pub reflections: Option<ReflectionsRecorded>,
  pub indirect: Option<RtgiOutput>,
}

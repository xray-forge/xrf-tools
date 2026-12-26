use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::wet::wet_targets::WetTargets;

/// Results of the earlier units the sun's light reads: the scene's trace, once built, the wetting's targets, and the
/// cascade filter's reach in texels.
#[derive(Clone, Copy)]
pub(crate) struct DirectLightInputs<'a> {
  pub traced: Option<TracedScene<'a>>,
  pub wet: WetTargets,
  pub filter_reach: u32,
}

use xrf_renderer_core::GraphTexture;

use crate::feature::weather::wet::wet_targets::WetTargets;

/// Results of the earlier units combine reads: the indirect light and the reflections, `None` when not drawn, the
/// wetting's targets, and how much of the sun each pixel sees.
#[derive(Clone, Copy)]
pub(crate) struct CombineInputs {
  pub indirect_light: Option<GraphTexture>,
  pub reflections: Option<GraphTexture>,
  pub wet: WetTargets,
  pub sun_seen: GraphTexture,
}

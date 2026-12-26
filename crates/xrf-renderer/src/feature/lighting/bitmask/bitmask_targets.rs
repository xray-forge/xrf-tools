use xrf_renderer_core::GraphTexture;

/// Targets of the bitmask search and its filter: the visibility and the occlusion combine reads, and, while lit, the
/// gathered and the filtered light.
#[derive(Clone, Copy)]
pub(crate) struct BitmaskTargets {
  pub searched: GraphTexture,
  pub filtered_occlusion: GraphTexture,
  pub lit_searched: Option<GraphTexture>,
  pub lit_filtered: Option<GraphTexture>,
}

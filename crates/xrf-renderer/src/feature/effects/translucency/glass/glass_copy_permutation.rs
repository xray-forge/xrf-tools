use xrf_renderer_core::ShaderPermutation;

/// Draw lists read by the glass copy's dispatch, the glass list of each layout.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct GlassCopyPermutation {
  pub glass_list_baked: u32,
  pub glass_list_tree: u32,
  pub glass_list_model: u32,
}

impl GlassCopyPermutation {
  /// Module of its pipelines.
  pub(crate) const MODULE: &'static str = "frame/glass_copy_dispatch";
}

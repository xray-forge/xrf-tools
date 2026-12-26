use xrf_renderer_core::ShaderPermutation;

/// Depth the tiled reductions keep: the nearest where set, else the farthest.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct PyramidReductionPermutation {
  pub is_nearest_reduction: bool,
}

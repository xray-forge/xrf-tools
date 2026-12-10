use xrf_renderer_core::ShaderPermutation;

/// Which depth the tiled reductions keep: the nearest where set, the farthest otherwise.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct PyramidReductionPermutation {
  pub is_nearest_reduction: bool,
}

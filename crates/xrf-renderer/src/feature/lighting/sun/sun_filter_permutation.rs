use xrf_renderer_core::ShaderPermutation;

/// Permutation by which the sun's cascades are read, fixed in the pipeline so `common/sun_shadow` compiles to it alone.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct SunFilterPermutation {
  /// Reach of the filter in texels each way, the count of its loops; negative to take it from the shadows' uniform.
  pub sun_filter_reach: i32,
  /// Whether a pixel where two cascades meet reads one of them, picked by dither, in place of a blend of both.
  pub is_sun_cascade_dithered: bool,
}

impl SunFilterPermutation {
  /// Shader module of the pipelines.
  pub(crate) const MODULE: &'static str = "frame/sun";
}

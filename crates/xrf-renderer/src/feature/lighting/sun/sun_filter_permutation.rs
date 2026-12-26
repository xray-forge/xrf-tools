use xrf_renderer_core::ShaderPermutation;

/// Reach of the sun's cascade filter in texels each way, fixed in the pipeline so `common/sun_shadow` compiles its
/// loops to that count.
///
/// A negative value takes the reach from the shadows' uniform.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct SunFilterPermutation {
  pub sun_filter_reach: i32,
}

impl SunFilterPermutation {
  /// Shader module of the pipelines.
  pub(crate) const MODULE: &'static str = "frame/sun";
}

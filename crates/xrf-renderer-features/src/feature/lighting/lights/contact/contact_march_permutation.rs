use xrf_renderer_core::ShaderPermutation;

/// Whether the lights' visibility reads the contact shadows marched for them.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct ContactMarchPermutation {
  pub contact_marched: bool,
}

impl ContactMarchPermutation {
  /// Shader module of the pipelines.
  pub(crate) const MODULE: &'static str = "frame/light_visibility";
}

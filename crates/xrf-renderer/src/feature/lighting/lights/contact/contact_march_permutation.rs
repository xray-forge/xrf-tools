use xrf_renderer_core::ShaderPermutation;

/// Whether the lamps' visibility and light read the contact shadows marched for them.
#[derive(Clone, Copy, Debug, ShaderPermutation)]
pub(crate) struct ContactMarchPermutation {
  pub contact_marched: bool,
}

impl ContactMarchPermutation {
  /// Shader modules of the pipelines: the lamps' visibility, and their light.
  pub(crate) const VISIBILITY_MODULE: &'static str = "frame/light_visibility";
  pub(crate) const LIGHTS_MODULE: &'static str = "frame/lights";
}

use xrf_renderer_contract::RenderLight;

/// Light in a scene, with the texture slot of its projector; `None` without one.
pub(crate) struct LightProxy {
  pub light: RenderLight,
  pub projector: Option<u32>,
}

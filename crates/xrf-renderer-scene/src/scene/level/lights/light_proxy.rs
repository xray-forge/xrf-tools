use xrf_visual::LightDescription;

/// Light in a scene, with the texture slot of its projector; `None` without one.
pub(crate) struct LightProxy {
  pub light: LightDescription,
  pub projector: Option<u32>,
}

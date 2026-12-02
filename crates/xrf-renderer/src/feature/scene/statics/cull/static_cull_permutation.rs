use xrf_renderer_core::ShaderPermutation;

/// View the static cull fills: the camera by default, or a shadow view: a kept light face (`is_finest`), the overhead
/// water map (`is_water`), a sun cascade keeping trees whose shadows reach the camera (`is_received`), or movable rows
/// drawn each frame (`is_movable`). Other shadows skip movable rows.
#[derive(Clone, Copy, Debug, Default, ShaderPermutation)]
pub(crate) struct StaticCullPermutation {
  pub is_shadow: bool,
  pub is_finest: bool,
  pub is_water: bool,
  pub is_received: bool,
  pub is_movable: bool,
}

impl StaticCullPermutation {
  /// The module whose pipelines it makes.
  pub(crate) const MODULE: &'static str = "static/cull";
}

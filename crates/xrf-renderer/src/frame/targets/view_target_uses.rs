/// Per-frame targets a view's frame writes, each created in the graph only when used.
///
/// They are the ambient occlusion pair, the haze map while the sky is hazed, the engine bloom's pair while the bloom is
/// shown or read by the distortion, and the specular target at the anchored light levels.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ViewTargetUses {
  pub is_occluded: bool,
  pub is_hazed: bool,
  pub is_engine_bloomed: bool,
  pub is_specular_split: bool,
}

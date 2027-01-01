use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;

/// Bindings that cull a group of shadow views: the scene with the group's lists and arguments, and its views.
pub(crate) struct ShadowCullDispatch {
  pub lists: StaticCullParameters,
  pub views: ShadowCullParameters,
  /// Whether any of the views keeps static rows.
  pub has_static: bool,
}

use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_object::RenderObject;
use crate::model::object::static_object_sky_visibility::StaticObjectSkyVisibility;

/// New lighting of a movable object for this frame ([`crate::RenderSceneUpdate::UpdateLighting`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectLighting {
  pub handle: ProxyHandle<RenderObject>,
  /// Light the level gives the object now, as in [`crate::StaticModelPlace::lighting`].
  pub lighting: Option<StaticObjectSkyVisibility>,
}

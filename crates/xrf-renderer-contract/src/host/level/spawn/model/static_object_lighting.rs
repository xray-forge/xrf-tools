use xrf_renderer_core::ProxyHandle;

use crate::host::level::spawn::model::static_object_hemisphere::StaticObjectHemisphere;
use crate::host::world::handle::render_object::RenderObject;

/// New lighting of a movable object for this frame ([`crate::RenderSceneUpdate::UpdateLighting`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectLighting {
  pub handle: ProxyHandle<RenderObject>,
  /// Light the level gives the object now, as in [`crate::StaticModelPlace::lighting`].
  pub lighting: Option<StaticObjectHemisphere>,
}

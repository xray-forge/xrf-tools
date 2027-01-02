use xrf_math::glam::Mat4;
use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_object::RenderObject;

/// New transform of a movable object for this frame ([`crate::RenderSceneUpdate::UpdateTransforms`]).
#[derive(Clone, Copy, Debug)]
pub struct StaticObjectTransform {
  pub handle: ProxyHandle<RenderObject>,
  /// Transform this frame in renderer space.
  pub transform: Mat4,
  /// Whether the object teleported, so no motion is drawn from its last position.
  pub is_teleport: bool,
}

use xrf_math::glam::Mat4;
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;

/// One movable object's transform update this frame, as [`crate::RenderSceneUpdate::UpdateTransforms`] carries it.
#[derive(Clone, Copy, Debug)]
pub struct StaticObjectTransform {
  pub handle: ProxyHandle<StaticObjectProxy>,
  /// Its `XFORM` this frame, in renderer space.
  pub transform: Mat4,
  /// Whether it is a teleport, put there rather than carried there: it then stood here the frame before as well, so it
  /// draws no motion from where it stood.
  pub is_teleport: bool,
}

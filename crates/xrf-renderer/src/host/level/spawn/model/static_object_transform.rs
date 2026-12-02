use xrf_math::glam::Mat4;
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;

/// Movable object transform update for this frame ([`crate::RenderSceneUpdate::UpdateTransforms`]).
#[derive(Clone, Copy, Debug)]
pub struct StaticObjectTransform {
  pub handle: ProxyHandle<StaticObjectProxy>,
  /// `XFORM` this frame in renderer space.
  pub transform: Mat4,
  /// Whether the object teleported rather than moved, so it draws no motion from its previous position.
  pub is_teleport: bool,
}

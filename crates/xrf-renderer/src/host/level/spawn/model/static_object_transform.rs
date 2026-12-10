use xrf_math::glam::Mat4;
use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_object::RenderObject;

/// Movable object transform update for this frame ([`crate::RenderSceneUpdate::UpdateTransforms`]).
#[derive(Clone, Copy, Debug)]
pub struct StaticObjectTransform {
  pub handle: ProxyHandle<RenderObject>,
  /// `XFORM` this frame in renderer space.
  pub transform: Mat4,
  /// Whether the object teleported rather than moved, so it draws no motion from its previous position.
  pub is_teleport: bool,
}

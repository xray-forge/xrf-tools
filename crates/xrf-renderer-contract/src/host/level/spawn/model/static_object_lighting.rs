use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_object::RenderObject;

/// Movable object lighting update for this frame ([`crate::RenderSceneUpdate::UpdateLighting`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectLighting {
  pub handle: ProxyHandle<RenderObject>,
  /// Its hemisphere cube, `+x +y +z -x -y -z` in renderer space, and its sky share, as a place holds them.
  pub lighting: Option<([f32; 6], f32)>,
}

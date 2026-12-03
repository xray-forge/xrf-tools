use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::item::object::static_object_proxy::StaticObjectProxy;

/// Movable object lighting update for this frame ([`crate::RenderSceneUpdate::UpdateLighting`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectLighting {
  pub handle: ProxyHandle<StaticObjectProxy>,
  /// Its hemisphere cube, `+x +y +z -x -y -z` in renderer space, and its sky share, as a place holds them.
  pub lighting: Option<([f32; 6], f32)>,
}

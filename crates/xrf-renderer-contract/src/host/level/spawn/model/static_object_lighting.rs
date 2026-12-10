use xrf_renderer_core::ProxyHandle;

use crate::host::level::spawn::model::static_object_hemisphere::StaticObjectHemisphere;
use crate::host::world::handle::render_object::RenderObject;

/// Movable object lighting update for this frame ([`crate::RenderSceneUpdate::UpdateLighting`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticObjectLighting {
  pub handle: ProxyHandle<RenderObject>,
  /// How the level lights it now, as its place holds it.
  pub lighting: Option<StaticObjectHemisphere>,
}

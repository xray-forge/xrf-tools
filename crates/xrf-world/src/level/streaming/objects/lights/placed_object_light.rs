use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderPlacedLight;
use xrf_renderer_core::ProxyHandle;

use crate::level::streaming::objects::lights::object_light_read::ObjectLightRead;

/// Light of a current object, with its lights in the scene.
pub(crate) struct PlacedObjectLight {
  pub read: Arc<ObjectLightRead>,
  /// Transform of the object in renderer space.
  pub transform: Mat4,
  /// Lights in the scene, one for each that was read; empty before.
  pub handles: Vec<ProxyHandle<RenderPlacedLight>>,
  /// Whether the scene holds the lights at `transform`.
  pub is_settled: bool,
}

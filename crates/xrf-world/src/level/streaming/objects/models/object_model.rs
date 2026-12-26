use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderModel, RenderModelSkeleton};
use xrf_renderer_core::ProxyHandle;

/// State of a visual used by scene objects.
pub(crate) enum ObjectModel {
  /// Requested from the workers; an unreadable visual stays in this state.
  Reading,
  /// In the scene, with its handle, local bounding sphere and, when skinned, posing skeleton.
  Posted {
    handle: ProxyHandle<RenderModel>,
    sphere: Vec4,
    skeleton: Option<RenderModelSkeleton>,
  },
  /// Refused by the scene; no object uses it again.
  Refused,
}

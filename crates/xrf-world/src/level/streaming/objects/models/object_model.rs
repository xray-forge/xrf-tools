use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderModel, RenderModelSkeleton};
use xrf_renderer_core::ProxyHandle;

/// State of a visual some scene object uses: reading, in the scene, or refused.
pub(crate) enum ObjectModel {
  /// Requested from the workers; stays so when unreadable, and no object uses it.
  Reading,
  /// In the scene at its handle, with its local bounding sphere and, when skinned, its posing skeleton.
  Posted {
    handle: ProxyHandle<RenderModel>,
    sphere: Vec4,
    skeleton: Option<RenderModelSkeleton>,
  },
  /// Refused by the scene; no object uses it again.
  Refused,
}

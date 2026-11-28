use xrf_math::glam::Vec4;
use xrf_renderer::{RenderModelSkeleton, StaticModelProxy};
use xrf_renderer_core::ProxyHandle;

/// A visual some object of the scene stands as: read on the workers, in the scene, or refused there.
pub(crate) enum ObjectModel {
  /// Asked of the workers; one whose visual could not be read stays so, and no object stands as it.
  Reading,
  /// In the scene at its handle, with its bounding sphere in its own space and the skeleton its objects are posed by
  /// where it is skinned.
  Posted {
    handle: ProxyHandle<StaticModelProxy>,
    sphere: Vec4,
    skeleton: Option<RenderModelSkeleton>,
  },
  /// The scene could not take it in: no object stands as it again.
  Refused,
}

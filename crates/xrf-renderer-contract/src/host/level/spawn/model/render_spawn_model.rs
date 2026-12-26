use xrf_material::XraySurfaceDescriptor;
use xrf_visual::VisualPackage;

use crate::host::level::spawn::model::render_model_skeleton::RenderModelSkeleton;

/// Visual of spawned objects, packed and posed, with the surface of each submesh.
#[derive(Debug)]
pub struct RenderSpawnModel {
  /// Name of the visual, as in [`crate::RenderLevelSpawn::visuals`].
  pub name: String,
  /// Geometry, posed with its skin baked in, or still skinned when [`Self::skeleton`] is set.
  pub package: VisualPackage,
  /// Surface of each submesh, in submesh order.
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// Skeleton of a model the renderer poses itself, or `None` for one that is already posed.
  pub skeleton: Option<RenderModelSkeleton>,
}

use xrf_material::Material;
use xrf_visual::VisualPackage;

use crate::host::level::spawn::model::render_model_skeleton::RenderModelSkeleton;

/// Visual of spawned objects, packed and posed, with the material of each submesh.
#[derive(Debug)]
pub struct RenderSpawnModel {
  /// Name of the visual, as in [`crate::RenderLevelSpawn::visuals`].
  pub name: String,
  /// Geometry, posed with its skin baked in, or still skinned when [`Self::skeleton`] is set.
  pub package: VisualPackage,
  /// Material of each submesh, in submesh order.
  pub materials: Vec<Material>,
  /// Skeleton of a model the renderer poses itself, or `None` for one that is already posed.
  pub skeleton: Option<RenderModelSkeleton>,
}

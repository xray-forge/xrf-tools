use xrf_math::glam::{Vec3, Vec4};

use crate::model::static_mesh_description::StaticMeshDescription;

/// Model to pack into a [`StaticModel`](crate::StaticModel): its meshes and its extent, in model space.
#[derive(Clone, Debug)]
pub struct StaticModelDescription<'a> {
  pub meshes: Vec<StaticMeshDescription<'a>>,
  /// Bounding sphere, as centre and radius.
  pub sphere: Vec4,
  /// Smallest and largest corner of the bounding box.
  pub bounds: [Vec3; 2],
  /// Number of bones that move a skinned model, or `None` for a model drawn as its meshes hold it.
  pub bones: Option<u32>,
}

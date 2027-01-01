use xrf_renderer_contract::RenderModelSkeleton;
use xrf_visual::{VisualDescription, VisualTransform};

/// Import of a visual's bones into the skeleton that the renderer poses.
pub struct RenderSkeletonImport;

impl RenderSkeletonImport {
  /// Returns the skeleton of a visual, or `None` when it has no skinned submesh or a bone has no bind transform.
  pub fn import(description: &VisualDescription) -> Option<RenderModelSkeleton> {
    let is_skinned: bool = description
      .submeshes
      .iter()
      .any(|submesh| submesh.geometry().is_some_and(|geometry| geometry.is_skinned));
    let binds: Vec<&VisualTransform> = description
      .bones
      .iter()
      .map(|bone| bone.bind_transform.as_ref())
      .collect::<Option<_>>()?;

    (is_skinned && !binds.is_empty()).then(|| RenderModelSkeleton {
      binds: binds.iter().flat_map(|bind| bind.to_floats()).collect(),
      pairs: description
        .bones
        .iter()
        .enumerate()
        .filter_map(|(child, bone)| bone.parent_index.map(|parent| (child as u16, parent as u16)))
        .collect(),
    })
  }
}

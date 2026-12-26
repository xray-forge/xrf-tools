use xrf_visual::{VisualDescription, VisualTransform};

/// Skeleton of a skinned model that the renderer poses.
///
/// `binds` holds each bone's bind transform in model space as twelve floats, three basis columns and the translation.
/// `pairs` holds the bones the skeleton overlay joins, child then parent.
#[derive(Clone, Debug, Default)]
pub struct RenderModelSkeleton {
  pub binds: Vec<f32>,
  pub pairs: Vec<(u16, u16)>,
}

impl RenderModelSkeleton {
  /// Returns the skeleton of a visual, or `None` when it has no skinned submesh or a bone has no bind transform.
  pub fn of_visual(description: &VisualDescription) -> Option<Self> {
    let is_skinned: bool = description
      .submeshes
      .iter()
      .any(|submesh| submesh.geometry().is_some_and(|geometry| geometry.skin.is_some()));
    let binds: Vec<&VisualTransform> = description
      .bones
      .iter()
      .map(|bone| bone.bind_transform.as_ref())
      .collect::<Option<_>>()?;

    (is_skinned && !binds.is_empty()).then(|| Self {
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

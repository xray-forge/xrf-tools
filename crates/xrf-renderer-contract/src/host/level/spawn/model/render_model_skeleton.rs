use xrf_visual::{VisualDescription, VisualTransform};

/// A skinned model's skeleton as the renderer poses it: each bone's bind in model space, twelve floats a bone (its
/// basis' three columns, then its translation), and the bones the overlay joins, child then parent.
#[derive(Clone, Debug, Default)]
pub struct RenderModelSkeleton {
  pub binds: Vec<f32>,
  pub pairs: Vec<(u16, u16)>,
}

impl RenderModelSkeleton {
  /// A visual's skeleton, where every bone carries its bind and a submesh hangs from them; none for one drawn as stored.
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

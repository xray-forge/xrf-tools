use xray_editable_object::EditableMesh;
use xrf_math::Aabb;

/// Box spanned by the vertex packing of an object (`CEditableObject::UpdateBox`).
pub(crate) struct ObjectBounds;

impl ObjectBounds {
  /// Returns the union of the stored bounds of every mesh, or `None` for an object without meshes.
  pub(crate) fn of(meshes: &[EditableMesh]) -> Option<Aabb> {
    meshes.iter().map(|mesh| mesh.bounds).reduce(|bounds, other| Aabb {
      min: bounds.min.min(&other.min),
      max: bounds.max.max(&other.max),
    })
  }
}

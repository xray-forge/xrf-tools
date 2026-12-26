use xrf_math::{Affine3d, Vector3d};

/// Element of a shape, `CShapeData::shape_def`, in the object's own space.
#[derive(Clone, Debug, PartialEq)]
pub enum EditableShapeElement {
  Sphere {
    center: Vector3d,
    radius: f32,
  },
  /// Matrix that places the unit box, `-0.5` to `0.5` on each axis.
  Box(Affine3d),
}

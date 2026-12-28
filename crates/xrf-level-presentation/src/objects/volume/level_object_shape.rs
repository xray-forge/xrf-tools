use serde::Serialize;
use xray_spawn::Shape;
use xrf_math::Vector3d;

use crate::objects::LevelObject;

/// Logic volume shape in renderer space relative to its object, as `CCF_Shape` tests it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelObjectShape {
  Sphere {
    center: Vector3d,
    radius: f32,
  },
  /// Unit cube transformed by `axes` and moved to `center`.
  Box {
    axes: [Vector3d; 3],
    center: Vector3d,
  },
}

impl From<&Shape> for LevelObjectShape {
  /// Converts an engine-space spawn shape, mirrored as the object transform is.
  ///
  /// Mirroring keeps a box's corners, since its unit cube is symmetric.
  fn from(shape: &Shape) -> Self {
    match shape {
      Shape::Sphere(sphere) => Self::Sphere {
        center: LevelObject::convert_to_renderer_space(&sphere.center),
        radius: sphere.radius,
      },
      Shape::Box(transform) => Self::Box {
        axes: [&transform.x_axis, &transform.y_axis, &transform.z_axis].map(LevelObject::convert_to_renderer_space),
        center: LevelObject::convert_to_renderer_space(&transform.translation),
      },
    }
  }
}

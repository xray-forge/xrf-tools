use xray_spawn::Shape;
use xrf_math::Vector3d;
use xrf_math::glam::{Affine3A, Vec3};

/// Shape of a volume, placed in its level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VolumeShape {
  Sphere {
    center: Vec3,
    radius: f32,
  },
  /// Box of any turn and sides.
  Box {
    /// Transform from the level to the unit cube centred on the origin, which the box becomes.
    to_unit: Affine3A,
    center: Vec3,
    /// Half the sides of the upright box around it.
    half: Vec3,
  },
}

impl VolumeShape {
  /// Places `shape`, which stands in its object's own space, by the object's `transform`. A box without an inside, flat
  /// along a side, is `None`.
  pub fn place(shape: &Shape, transform: &Affine3A) -> Option<Self> {
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

    match shape {
      Shape::Sphere(sphere) => Some(Self::Sphere {
        center: transform.transform_point3(convert(&sphere.center)),
        radius: sphere.radius,
      }),
      Shape::Box(sides) => {
        let from_unit: Affine3A = *transform
          * Affine3A::from_cols(
            convert(&sides.x_axis).into(),
            convert(&sides.y_axis).into(),
            convert(&sides.z_axis).into(),
            convert(&sides.translation).into(),
          );
        let axes = from_unit.matrix3;

        (axes.determinant() != 0.0).then(|| Self::Box {
          to_unit: from_unit.inverse(),
          center: Vec3::from(from_unit.translation),
          half: Vec3::from(axes.x_axis.abs() + axes.y_axis.abs() + axes.z_axis.abs()) * 0.5,
        })
      }
    }
  }

  /// Returns whether `point` is inside, its surface included.
  pub fn contains(&self, point: Vec3) -> bool {
    match self {
      Self::Sphere { center, radius } => center.distance_squared(point) <= radius * radius,
      Self::Box { to_unit, .. } => to_unit.transform_point3(point).abs().max_element() <= 0.5,
    }
  }

  /// Returns the low and high corners of the upright box around it.
  pub fn get_bounds(&self) -> (Vec3, Vec3) {
    let (center, half): (Vec3, Vec3) = match self {
      Self::Sphere { center, radius } => (*center, Vec3::splat(*radius)),
      Self::Box { center, half, .. } => (*center, *half),
    };

    (center - half, center + half)
  }
}

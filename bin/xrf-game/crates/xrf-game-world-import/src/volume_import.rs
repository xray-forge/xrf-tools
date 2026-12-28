use xray_spawn::{AlifeObjectInherited, Shape};
use xrf_game_volumes::{VolumePart, VolumePartShape};
use xrf_math::Vector3d;
use xrf_math::glam::{Mat3, Vec3};

/// Reader of the shapes in spawn packets into volume parts.
pub(crate) struct VolumeImport;

impl VolumeImport {
  /// Returns the volume of the object that `inherited` tells of: a restrictor or a kind built on it. `None` without
  /// shapes.
  ///
  /// A ladder and a smart cover have shapes too, but those are no space to be in.
  pub(crate) fn read_part(inherited: &AlifeObjectInherited) -> Option<VolumePart> {
    if matches!(
      inherited,
      AlifeObjectInherited::CseAlifeObjectClimable(_) | AlifeObjectInherited::SeSmartCover(_)
    ) {
      return None;
    }

    let shapes: Vec<VolumePartShape> = inherited.get_shapes()?.iter().map(Self::create_shape).collect();

    (!shapes.is_empty()).then_some(VolumePart { shapes })
  }

  fn create_shape(shape: &Shape) -> VolumePartShape {
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

    match shape {
      Shape::Sphere(sphere) => VolumePartShape::Sphere {
        center: convert(&sphere.center),
        radius: sphere.radius,
      },
      Shape::Box(sides) => VolumePartShape::Box {
        center: convert(&sides.translation),
        sides: Mat3::from_cols(convert(&sides.x_axis), convert(&sides.y_axis), convert(&sides.z_axis)),
      },
    }
  }
}

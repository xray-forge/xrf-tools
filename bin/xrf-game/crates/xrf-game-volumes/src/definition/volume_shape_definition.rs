use xrf_game_definition::Definition;
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Vector3d};

use crate::part::volume_part_shape::VolumePartShape;

/// Shape of a volume, a ball with a `radius` or a box with a `size`.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct VolumeShapeDefinition {
  /// Center in the object's own space.
  #[field(default = "0, 0, 0", unit = "metres")]
  pub center: Vec3,
  /// Radius, which makes it a ball.
  #[field(above = 0, unit = "metres")]
  pub radius: Option<f32>,
  /// Whole sides along the object's own axes, which make it a box.
  #[field(above = 0, unit = "metres")]
  pub size: Option<Vec3>,
  /// Turn of a box about the object's own axes, as the object's `rotation` is written.
  #[field(default = "0, 0, 0", unit = "degrees")]
  pub rotation: Vec3,
}

impl VolumeShapeDefinition {
  /// Creates the shape; `None` for one with neither a radius nor a size, or with both.
  pub fn create_shape(&self) -> Option<VolumePartShape> {
    match (self.radius, self.size) {
      (Some(radius), None) => Some(VolumePartShape::Sphere {
        center: self.center,
        radius,
      }),
      (None, Some(size)) => Some(VolumePartShape::Box {
        center: self.center,
        sides: self.create_turn() * Mat3::from_diagonal(size),
      }),
      _ => None,
    }
  }

  fn create_turn(&self) -> Mat3 {
    let turn: Affine3d = Affine3d::from_xyz(&Vector3d::from(self.rotation.map(f32::to_radians)));

    Mat3::from_cols(
      Vec3::from(&turn.x_axis),
      Vec3::from(&turn.y_axis),
      Vec3::from(&turn.z_axis),
    )
  }
}

use xrf_game_objects::PlacementKey;
use xrf_math::glam::{Affine3A, Vec3};
use xrf_math::{Affine3d, Vector3d};

use crate::part::volume_part::VolumePart;
use crate::shape::volume_shape::VolumeShape;

/// Volume of a level, the space that any of its shapes takes.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelVolume {
  /// Placement of the object it belongs to.
  pub placement: PlacementKey,
  pub shapes: Vec<VolumeShape>,
}

impl LevelVolume {
  /// Places the volume `part` of the object `placement` at its `position` and its angles `direction` (`setXYZ`). A box
  /// without an inside is logged and left out, and a volume of none but those is `None`.
  pub fn place(placement: PlacementKey, position: Vec3, direction: Vec3, part: &VolumePart) -> Option<Self> {
    let turn: Affine3d = Affine3d::from_xyz(&Vector3d::from(direction));
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);
    let transform: Affine3A = Affine3A::from_cols(
      convert(&turn.x_axis).into(),
      convert(&turn.y_axis).into(),
      convert(&turn.z_axis).into(),
      position.into(),
    );
    let mut shapes: Vec<VolumeShape> = Vec::new();

    for shape in &part.shapes {
      match VolumeShape::place(shape, &transform) {
        Some(shape) => shapes.push(shape),
        None => log::warn!("Volume '{placement}': a box without an inside is left out"),
      }
    }

    (!shapes.is_empty()).then_some(Self { placement, shapes })
  }

  /// Returns whether `point` is inside.
  pub fn contains(&self, point: Vec3) -> bool {
    self.shapes.iter().any(|shape| shape.contains(point))
  }
}

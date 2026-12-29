use xrf_game_definition::Definition;
use xrf_game_objects::PlacementKey;
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Vector3d};

use crate::ladder::movement_ladder::MovementLadder;

/// Ladder that a placed object is: a box around its center. The longest side is the run, the middle one the width and
/// the shortest the thickness, whose axis points toward the climber.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct LadderPart {
  /// Whole sides along the object's own axes. A ladder thinner than 0.4 metres grows to that at its back.
  #[field(min = 0, unit = "metres")]
  pub size: Vec3,
}

impl LadderPart {
  /// Creates the ladder of the object of `placement` at `position`, turned by `rotation` in radians (`setXYZ`).
  pub fn create_ladder(&self, placement: PlacementKey, position: Vec3, rotation: Vec3) -> MovementLadder {
    let turn: Affine3d = Affine3d::from_xyz(&Vector3d::from(rotation));
    let convert = |vector: &Vector3d| Vec3::new(vector.x, vector.y, vector.z);

    MovementLadder::new(
      placement,
      position,
      Mat3::from_cols(convert(&turn.x_axis), convert(&turn.y_axis), convert(&turn.z_axis)),
      self.size / 2.0,
    )
  }
}

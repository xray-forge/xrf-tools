use xrf_math::Vector3d;

/// Pose of an object at one time of its motion, the outputs of `COMotion::_Evaluate`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnmPose {
  /// Position from the x, y and z channels.
  pub position: Vector3d,
  /// Rotation as an object animator passes it to `setXYZi`: pitch in `x`, heading in `y` and bank in `z`.
  pub rotation: Vector3d,
}

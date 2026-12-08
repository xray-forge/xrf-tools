use xrf_math::Vector3d;

/// Where a motion has its object at one time, `COMotion::_Evaluate`'s two outputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnmPose {
  /// The position channels, x, y and z.
  pub position: Vector3d,
  /// The rotation as an object animator hands it to `setXYZi`: the pitch in `x`, the heading in `y` and the bank in
  /// `z`.
  pub rotation: Vector3d,
}

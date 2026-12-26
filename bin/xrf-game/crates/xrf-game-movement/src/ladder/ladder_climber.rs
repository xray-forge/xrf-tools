use xrf_math::glam::Vec3;

/// Walking actor as climbing reads it in a step (`CPHCharacter` in `CElevatorState`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LadderClimber {
  /// Centre of the foot sphere (`GetFootCenter`).
  pub foot: Vec3,
  /// Radius of the foot sphere (`FootRadius`).
  pub radius: f32,
  /// Height of the standing body over the feet, in metres.
  pub height: f32,
  /// Unit view direction, pitch included (`CamDir`).
  pub look: Vec3,
  /// Control acceleration along the ground in m/s² (`ControlAccel`).
  pub control: Vec3,
}

impl LadderClimber {
  /// Cosine of the widest horizontal angle between the view and a direction the actor looks along (`look_angle_cosine`,
  /// 22.5°).
  const LOOK_COSINE: f32 = 0.923_879_5;

  /// Returns whether the actor looks horizontally within the look angle of `direction` (`dXZDotNormalized`).
  pub(crate) fn is_looking_along(&self, direction: Vec3) -> bool {
    let flat = |vector: Vec3| Vec3::new(vector.x, 0.0, vector.z).normalize_or_zero();

    flat(direction).dot(flat(self.look)) > Self::LOOK_COSINE
  }
}

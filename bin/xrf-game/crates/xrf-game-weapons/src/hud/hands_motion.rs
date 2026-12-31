/// Timing of one motion of the first-person hands.
#[derive(Clone, Debug, PartialEq)]
pub struct HandsMotion {
  /// Length at the sample rate, in seconds, as X-Ray's `CMotion::GetLength`.
  pub length: f32,
  /// Playback rate from the motion's definition, `CMotionDef::Dequantize(speed)`.
  pub speed: f32,
  /// Whether the motion holds its last key (`esmStopAtEnd`). Only such a motion ends a weapon state.
  pub is_stopped_at_end: bool,
  /// Name and opening second of each mark interval, in the order of the definition.
  pub marks: Vec<(String, f32)>,
}

impl HandsMotion {
  /// Returns the seconds the motion plays for at its own rate; `None` for one that never ends.
  pub fn find_end(&self) -> Option<f32> {
    (self.is_stopped_at_end && self.speed > 0.0).then_some(self.length / self.speed)
  }
}

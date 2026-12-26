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

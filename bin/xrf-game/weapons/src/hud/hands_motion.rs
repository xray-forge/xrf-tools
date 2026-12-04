/// One motion of the first-person hands as weapon timing reads it: its length, rate, whether it holds at its end, and
/// the marks it passes.
#[derive(Clone, Debug, PartialEq)]
pub struct HandsMotion {
  /// Seconds at the sample rate, `CMotion::GetLength`.
  pub length: f32,
  /// The rate its definition plays it at, `CMotionDef::Dequantize(speed)`.
  pub speed: f32,
  /// Whether it holds its last key (`esmStopAtEnd`): only such a motion ends a weapon state.
  pub is_stopped_at_end: bool,
  /// Each interval of its marks by name and the second it opens at, in the order the definition lists them.
  pub marks: Vec<(String, f32)>,
}

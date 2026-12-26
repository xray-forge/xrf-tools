/// Length, speed and marks of a motion, read from its definition by [`crate::AnimatedSkeleton::find_clip_info`] without
/// decoding its keys.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationClipInfo {
  /// Length in seconds at the sample rate, `CMotion::GetLength`.
  pub length: f32,
  /// Playback speed, `CMotionDef::Speed`, or 1 when the stored speed quantises to zero.
  pub speed: f32,
  /// Whether the motion holds its last key rather than looping, `esmStopAtEnd`.
  pub is_stopped_at_end: bool,
  /// Name of each mark and the spans it covers, in seconds, in the definition's order (`CMotionDef::marks`).
  pub marks: Vec<(String, Vec<(f32, f32)>)>,
}

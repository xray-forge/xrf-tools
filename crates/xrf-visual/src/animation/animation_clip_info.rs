/// How a motion plays and what it marks, read from its definition without decoding its keys, as gameplay times states
/// by motions it never draws: [`crate::AnimatedSkeleton::find_clip_info`].
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationClipInfo {
  /// Seconds at the sample rate, `CMotion::GetLength`.
  pub length: f32,
  /// The rate it plays at, `CMotionDef::Speed`.
  pub speed: f32,
  /// Whether it holds its last key rather than looping, `esmStopAtEnd`.
  pub is_stopped_at_end: bool,
  /// Each mark's name and the spans of seconds into the motion it covers, `CMotionDef::marks`, in the definition's order.
  pub marks: Vec<(String, Vec<(f32, f32)>)>,
}

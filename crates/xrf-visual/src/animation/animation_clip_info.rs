use xrf_skeleton::ClipMark;

/// Length, speed and marks of a motion, found by [`crate::AnimatedSkeleton::find_clip_info`] without
/// decoding its keys.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationClipInfo {
  /// Length in seconds at the motion's frame rate, `CMotion::GetLength`.
  pub length: f32,
  /// Playback speed, `CMotionDef::Speed`.
  pub speed: f32,
  /// Whether the motion holds its last key rather than looping, `esmStopAtEnd`.
  pub is_stopped_at_end: bool,
  /// Marks in the definition's order (`CMotionDef::marks`).
  pub marks: Vec<ClipMark>,
}

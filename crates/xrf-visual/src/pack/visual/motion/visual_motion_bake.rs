use serde::Serialize;

/// Description of a baked motion, without its frames.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualMotionBake {
  pub name: String,
  /// Number of baked frames: the length of the longest key stream, not the count the motion declares.
  pub frame_count: u32,
  pub bone_count: u32,
  /// Playing time in seconds, at the format's sample rate and the engine's playback speed.
  pub duration: f32,
  /// Playback speed as stored in the motion's definition.
  pub speed: f32,
  /// Number of bones the motion drives; the others keep their bind pose.
  pub animated_bone_count: u32,
  /// Floats per bone transform in the baked buffer.
  pub floats_per_bone: u32,
}

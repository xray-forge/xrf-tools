use xrf_audio_scene::AudioSceneFrame;

/// Sound of a scene at one moment of its level's clock, sent to the host.
///
/// Frames come from a pool that the sink refills, so a warm world allocates none.
#[derive(Clone, Debug, Default)]
pub struct WorldSoundFrame {
  /// Audio frame, with the scene's `RenderSceneId` as its `scene` and the level's clock as its `time`. Only the
  /// listener's scene is heard; the others play on silently.
  pub sound: Box<AudioSceneFrame>,
  /// Whether a sequence draws the frame at its own time. Such frames play from the sequence's start, identically on
  /// every draw from that time.
  pub is_sequence: bool,
}

use xrf_audio::{AudioSceneReport, AudioServer};
use xrf_error::XrfResult;

/// Audio queries of a developer panel: scene descriptions including mixer gains. Implemented by the audio server or a
/// test double.
pub(crate) trait GameSoundServer {
  /// Describes the world scene `scene` as it plays now; `None` when the audio has not taken it.
  ///
  /// # Errors
  ///
  /// Returns an error when the audio does not answer.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>>;
}

impl GameSoundServer for AudioServer {
  /// Waits for the audio control thread, which answers when the request wakes it.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>> {
    Self::describe_scene(self, scene)
  }
}

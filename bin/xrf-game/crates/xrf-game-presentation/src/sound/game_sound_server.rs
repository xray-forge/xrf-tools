use xrf_audio::{AudioSceneReport, AudioServer};
use xrf_error::XrfResult;

/// Source of audio scene descriptions for a developer panel: the audio server, or a test double.
pub trait GameSoundServer {
  /// Describes the world's scene `scene` as it plays now, or returns `None` when the audio has not taken it.
  ///
  /// # Errors
  ///
  /// Returns an error when the audio does not answer.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>>;
}

impl GameSoundServer for AudioServer {
  /// Waits for the audio's control thread, which the request wakes.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>> {
    Self::describe_scene(self, scene)
  }
}

use xrf_audio::{AudioSceneReport, AudioServer};
use xrf_error::XrfResult;

/// What a developer panel asks of the audio a level plays through: how it hears a scene, the mixer's gains among it.
/// The audio server, which a test stands in for.
pub(crate) trait GameSoundServer {
  /// How the scene the world names `scene` plays now, none for a scene the audio has not taken.
  ///
  /// # Errors
  ///
  /// Returns why the audio did not answer.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>>;
}

impl GameSoundServer for AudioServer {
  /// Waits for the audio's control thread, which answers as the request wakes it.
  fn describe_scene(&self, scene: u32) -> XrfResult<Option<AudioSceneReport>> {
    Self::describe_scene(self, scene)
  }
}

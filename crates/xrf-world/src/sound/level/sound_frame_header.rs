use xrf_audio_scene::AudioBus;
use xrf_renderer_contract::RenderSceneId;

/// What a scene's sound frame says of where it is heard, beside what plays: the scene, the buses heard, whether its room
/// is the one the mixer's reverb follows, and whether a sequence draws it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SoundFrameHeader {
  pub scene: RenderSceneId,
  /// Which of the audio's buses are heard, by [`AudioBus::get_index`].
  pub heard: [bool; AudioBus::COUNT],
  pub is_room_heard: bool,
  pub is_sequence: bool,
}

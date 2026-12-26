use xrf_audio_scene::AudioBus;
use xrf_renderer_contract::RenderSceneId;

/// Data of a scene's sound frame besides its emitters: the scene, the buses heard, whether the reverb follows its room,
/// and whether a sequence draws it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SoundFrameHeader {
  pub scene: RenderSceneId,
  /// Whether each audio bus is heard, by [`AudioBus::get_index`].
  pub heard: [bool; AudioBus::COUNT],
  pub is_room_heard: bool,
  pub is_sequence: bool,
}

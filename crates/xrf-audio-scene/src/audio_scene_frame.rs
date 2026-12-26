use std::time::Duration;

use crate::audio_bus::AudioBus;
use crate::audio_engine_profile::AudioEngineProfile;
use crate::audio_listener::AudioListener;
use crate::audio_scene_emitter::AudioSceneEmitter;

/// Sound of a scene at one moment on its clock, from which the control thread plays on until the next frame.
///
/// Frames go through an [`crate::AudioSceneProducer`] and come back to be refilled.
#[derive(Clone, Debug, Default)]
pub struct AudioSceneFrame {
  /// Host's id of the scene, by which its report is requested.
  pub scene: u32,
  /// Time of the frame on the scene's clock.
  pub time: Duration,
  pub profile: AudioEngineProfile,
  /// Whether the scene is heard; one that is not fades out and plays on silently.
  pub is_audible: bool,
  /// Whether the mixer's one reverb follows this scene's simulated room. The host marks at most one scene at a time;
  /// with none, the reverb falls silent.
  pub is_room_heard: bool,
  pub listener: AudioListener,
  /// Whether each bus of the scene is heard, by [`AudioBus::get_index`].
  pub heard: [bool; AudioBus::COUNT],
  pub emitters: Vec<AudioSceneEmitter>,
}

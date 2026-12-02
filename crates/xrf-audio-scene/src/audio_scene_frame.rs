use std::time::Duration;

use crate::audio_bus::AudioBus;
use crate::audio_engine_profile::AudioEngineProfile;
use crate::audio_listener::AudioListener;
use crate::audio_scene_emitter::AudioSceneEmitter;

/// A scene's sound at a moment on its clock, which the control thread plays on from until the next frame. Frames travel
/// through an [`crate::AudioSceneProducer`] and come back to be refilled.
#[derive(Clone, Debug, Default)]
pub struct AudioSceneFrame {
  /// The host's id for the scene, which its report is asked by.
  pub scene: u32,
  /// The scene's clock as of the frame.
  pub time: Duration,
  pub profile: AudioEngineProfile,
  /// Whether it is heard; a scene not heard fades out and plays on, silent.
  pub is_audible: bool,
  /// Whether its room is the one heard: the mixer has one reverb, which follows this scene's simulated room. The host
  /// names at most one such scene at a time; with none, the reverb falls silent.
  pub is_room_heard: bool,
  pub listener: AudioListener,
  /// Which buses of its sound are heard, by [`AudioBus::get_index`].
  pub heard: [bool; AudioBus::COUNT],
  pub emitters: Vec<AudioSceneEmitter>,
}

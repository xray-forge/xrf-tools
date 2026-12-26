use xrf_audio_scene::AudioSceneFrame;

use crate::host::sound::sink::world_sound_frame::WorldSoundFrame;

/// Host audio that plays a scene's sound frames and returns the finished ones for reuse.
pub trait WorldSoundSink: Send + 'static {
  /// Takes the scene's latest frame; a frame that cannot be delivered is dropped and replaced by the next.
  fn send(&mut self, frame: WorldSoundFrame);

  /// Takes back a finished frame for reuse, or `None` while the sink holds them all.
  fn take_spent(&mut self) -> Option<Box<AudioSceneFrame>>;
}

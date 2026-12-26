use crate::host::sound::world_sound::WorldSound;

/// Sound channel of an ambient, `CEnvAmbient::SSndChannel`, which plays one of its sounds at a time around the camera.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldSoundChannel {
  pub sounds: Vec<WorldSound>,
  /// Nearest and farthest distance from the camera in metres, `m_sound_dist`.
  pub distance: [f32; 2],
  /// Waits in milliseconds, `m_sound_period`: the first sound waits between the first two values, and each later one
  /// between the last two, counted from the end of the sound before it.
  pub period: [u32; 4],
}

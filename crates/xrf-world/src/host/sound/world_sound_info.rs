use std::time::Duration;

/// Length and channels of a sound file, and the settings it plays by: those X-Ray keeps in the file itself
/// (`CSoundRender_Source::LoadWave`), or those a host has for it. A stereo sound always plays 2D.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSoundInfo {
  /// Length at the sound's own rate, `get_length_sec`.
  pub length: Duration,
  pub is_stereo: bool,
  /// Distances in metres up to which the sound plays at full volume and beyond which it is silent.
  pub min_distance: f32,
  pub max_distance: f32,
  pub base_volume: f32,
  /// Whether walls muffle the sound.
  pub is_occluded: bool,
}

impl Default for WorldSoundInfo {
  /// Returns the defaults of `SoundSourceInfo`, for one second of mono sound.
  fn default() -> Self {
    Self {
      length: Duration::from_secs(1),
      is_stereo: false,
      min_distance: 1.0,
      max_distance: 300.0,
      base_volume: 1.0,
      is_occluded: true,
    }
  }
}

/// Settings of a sound file, whoever plays it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundSettings {
  /// Distance in metres up to which the sound plays at full volume.
  pub min_distance: f32,
  /// Distance in metres from which the sound is silent.
  pub max_distance: f32,
  /// Factor on the volume of the recording.
  pub volume: f32,
  /// Distance in metres up to which creatures hear the sound.
  pub noise_distance: f32,
  /// Whether walls muffle the sound.
  pub is_occluded: bool,
}

impl SoundSettings {
  /// Kind of the definitions that name settings for sounds and rules to share.
  pub const PRESET_KIND: &'static str = "sound_preset";
}

impl Default for SoundSettings {
  /// Returns the settings of a sound that nothing sets, those X-Ray gives a sound with no comment.
  fn default() -> Self {
    Self {
      min_distance: 1.0,
      max_distance: 300.0,
      volume: 1.0,
      noise_distance: 300.0,
      is_occluded: true,
    }
  }
}

use crate::settings::sound_settings::SoundSettings;

/// Layer of a sound: recordings that stand for each other, and how they play.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundLayer {
  /// Name in the sound, `None` for the sound's own layer, whose files it lists itself.
  pub name: Option<String>,
  /// Paths of the recordings under `sounds`, without the extension. Each play takes one of them.
  pub files: Vec<String>,
  /// Distance in metres up to which the layer plays at full volume.
  pub min_distance: f32,
  /// Distance in metres from which the layer is silent.
  pub max_distance: f32,
  /// Factor on the volume of the recordings.
  pub volume: f32,
  /// Whether walls muffle the layer.
  pub is_occluded: bool,
}

impl SoundLayer {
  /// Creates a layer of `files` that plays by `settings`, whose `noise_distance` is the sound's and not a layer's.
  pub fn new(name: Option<String>, files: Vec<String>, settings: &SoundSettings) -> Self {
    let SoundSettings {
      min_distance,
      max_distance,
      volume,
      noise_distance: _,
      is_occluded,
    } = *settings;

    Self {
      name,
      files,
      min_distance,
      max_distance,
      volume,
      is_occluded,
    }
  }
}

use crate::settings::sound_settings::SoundSettings;

/// Settings that a sound, a layer or a rule sets. The others are `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundSettingsOverride {
  /// Name of the preset that has every setting left out here.
  pub preset: Option<String>,
  pub min_distance: Option<f32>,
  pub max_distance: Option<f32>,
  pub volume: Option<f32>,
  pub noise_distance: Option<f32>,
  pub is_occluded: Option<bool>,
}

impl SoundSettingsOverride {
  /// Takes each setting that is not set yet from `other`. The preset stays as it is.
  pub(crate) fn fill_from(&mut self, other: &Self) {
    // Written whole, so that a setting added to the type cannot be left out here.
    *self = Self {
      preset: self.preset.take(),
      min_distance: self.min_distance.or(other.min_distance),
      max_distance: self.max_distance.or(other.max_distance),
      volume: self.volume.or(other.volume),
      noise_distance: self.noise_distance.or(other.noise_distance),
      is_occluded: self.is_occluded.or(other.is_occluded),
    };
  }

  /// Returns the settings with each that is not set yet taken from the first of `others` that sets it.
  pub(crate) fn fill_from_all<'a>(&self, others: impl IntoIterator<Item = &'a Self>) -> Self {
    let mut filled: Self = self.clone();

    for other in others {
      filled.fill_from(other);
    }

    filled
  }

  /// Returns `base` with the settings set here in place of its own.
  pub(crate) fn apply_to(&self, base: &SoundSettings) -> SoundSettings {
    SoundSettings {
      min_distance: self.min_distance.unwrap_or(base.min_distance),
      max_distance: self.max_distance.unwrap_or(base.max_distance),
      volume: self.volume.unwrap_or(base.volume),
      noise_distance: self.noise_distance.unwrap_or(base.noise_distance),
      is_occluded: self.is_occluded.unwrap_or(base.is_occluded),
    }
  }
}

/// Sets every setting, and no preset.
impl From<&SoundSettings> for SoundSettingsOverride {
  fn from(settings: &SoundSettings) -> Self {
    let SoundSettings {
      min_distance,
      max_distance,
      volume,
      noise_distance,
      is_occluded,
    } = *settings;

    Self {
      preset: None,
      min_distance: Some(min_distance),
      max_distance: Some(max_distance),
      volume: Some(volume),
      noise_distance: Some(noise_distance),
      is_occluded: Some(is_occluded),
    }
  }
}

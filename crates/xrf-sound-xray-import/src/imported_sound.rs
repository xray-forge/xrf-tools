use xray_sound::{XraySoundGameType, XraySoundParameters};
use xrf_error::{XrfError, XrfResult};
use xrf_sound_definition::SoundSettings;

/// Settings of one X-Ray sound, with what no setting of ours holds.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedSound {
  pub settings: SoundSettings,
  /// Whether the settings are X-Ray's defaults, as the sound has none of its own.
  pub is_default: bool,
  /// Name that X-Ray's sound editor gives the sound's type for the AI, `None` for an undefined one.
  pub game_type: Option<String>,
  /// Quality that the SDK encodes the sound with, which only a thumbnail has.
  pub quality: Option<f32>,
}

impl ImportedSound {
  /// Reads the settings of `parameters`, `None` for a sound that has none.
  ///
  /// # Errors
  ///
  /// Returns an error when a distance or the volume is below zero, which no setting can be.
  pub(crate) fn read(parameters: Option<&XraySoundParameters>) -> XrfResult<Self> {
    let XraySoundParameters {
      min_distance,
      max_distance,
      base_volume,
      game_type,
      max_ai_distance,
    } = parameters.cloned().unwrap_or_default();

    if let Some((name, value)) = [
      ("minimum distance", min_distance),
      ("maximum distance", max_distance),
      ("base volume", base_volume),
      ("maximum AI distance", max_ai_distance),
    ]
    .into_iter()
    .find(|(_, value)| *value < 0.0)
    {
      return Err(XrfError::invalid(format!("The sound's {name} is {value}, below zero")));
    }

    Ok(Self {
      settings: SoundSettings {
        min_distance,
        max_distance,
        volume: base_volume,
        noise_distance: max_ai_distance,
        is_occluded: game_type != XraySoundGameType::WorldAmbient,
      },
      is_default: parameters.is_none(),
      game_type: (game_type != XraySoundGameType::Undefined).then(|| game_type.label()),
      quality: None,
    })
  }
}

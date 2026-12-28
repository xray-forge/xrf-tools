use serde::Serialize;
use xray_sound::{SoundFile, SoundMetadata};

use crate::preview::descriptor::AudioSourceParameters;

/// Stream header and X-Ray parameters of a sound.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AudioDescriptor {
  /// Number of channels, absent when the bytes have no readable stream header.
  pub channels: Option<u16>,
  /// Sample rate in hertz, absent when the bytes have no readable stream header.
  pub sample_rate: Option<u32>,
  /// Absent for a sound without a recognized X-Ray comment, for which the engine uses its defaults.
  pub parameters: Option<AudioSourceParameters>,
}

impl AudioDescriptor {
  /// Describes a sound from its bytes, leaving out the parts that cannot be parsed.
  pub(crate) fn of(name: &str, bytes: &[u8]) -> Self {
    // A sound that cannot be parsed still gets a preview, because many mods ship ogg files the X-Ray tools did not
    // write.
    let sound: Option<SoundFile> = match SoundFile::read_from_bytes(bytes) {
      Ok(sound) => Some(sound),
      Err(error) => {
        log::warn!("Sound '{name}' carries no readable x-ray headers: {error}");

        None
      }
    };

    Self {
      channels: sound.as_ref().map(|it| it.vorbis.channels),
      sample_rate: sound.as_ref().map(|it| it.vorbis.sample_rate),
      parameters: sound.as_ref().and_then(|it| match &it.metadata {
        SoundMetadata::XRay { parameters, .. } => Some(AudioSourceParameters::from(parameters)),
        SoundMetadata::EngineDefaults => None,
      }),
    }
  }
}

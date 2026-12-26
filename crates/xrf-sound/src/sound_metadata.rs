use serde::{Deserialize, Serialize};

use crate::vorbis::vorbis_comment::VorbisComment;
use crate::xray::xray_sound_comment_version::XraySoundCommentVersion;
use crate::xray::xray_sound_parameters::XraySoundParameters;

/// Origin of the parameters the engine plays a sound with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum SoundMetadata {
  /// The sound has no X-Ray comment the engine recognizes, so the engine's built-in parameters apply.
  EngineDefaults,
  XRay {
    version: XraySoundCommentVersion,
    parameters: XraySoundParameters,
  },
}

impl SoundMetadata {
  /// Reads the X-Ray parameters of the first comment, as `CSoundRender_Source::LoadWave` does.
  pub(crate) fn read(comment: &VorbisComment) -> Result<Self, String> {
    let Some(first) = comment.get_first() else {
      return Ok(Self::EngineDefaults);
    };

    Ok(match XraySoundParameters::read(first)? {
      Some((version, parameters)) => Self::XRay { version, parameters },
      None => Self::EngineDefaults,
    })
  }

  /// Returns the parameters the engine plays the sound with, its own or the engine's defaults.
  pub fn get_parameters(&self) -> XraySoundParameters {
    match self {
      Self::EngineDefaults => XraySoundParameters::default(),
      Self::XRay { parameters, .. } => parameters.clone(),
    }
  }
}

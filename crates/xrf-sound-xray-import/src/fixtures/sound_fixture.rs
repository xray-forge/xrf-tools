use xray_sound::{SoundFile, XraySoundGameType, XraySoundParameters};
use xray_thm::ThmSoundFile;
use xrf_error::XrfResult;
use xrf_sound::fixtures::VorbisNoiseFixture;

/// Sound with X-Ray's parameters, as the game or the SDK keeps it.
#[derive(Clone, Debug, Default)]
pub struct SoundFixture {
  pub parameters: XraySoundParameters,
}

impl SoundFixture {
  /// Creates a sound that is heard up to `max_distance`, and everything else by default.
  pub fn heard_up_to(max_distance: f32) -> Self {
    Self {
      parameters: XraySoundParameters {
        max_distance,
        ..XraySoundParameters::default()
      },
    }
  }

  /// Returns the sound with X-Ray's type "World ambient".
  #[must_use]
  pub fn with_ambient_type(mut self) -> Self {
    self.parameters.game_type = XraySoundGameType::WorldAmbient;
    self
  }

  /// Renders a game sound with the parameters in its comment.
  ///
  /// # Errors
  ///
  /// Returns an error when the game would refuse the parameters.
  pub fn render_ogg(&self) -> XrfResult<Vec<u8>> {
    SoundFile::write_parameters(&Self::render_ogg_without_comment(), &self.parameters)
  }

  /// Renders a game sound with no comment.
  pub fn render_ogg_without_comment() -> Vec<u8> {
    VorbisNoiseFixture::sound(1, 3)
  }

  /// Renders the SDK's thumbnail of a sound that is encoded with `quality`.
  ///
  /// # Errors
  ///
  /// Returns an error when the thumbnail cannot be written.
  pub fn render_thumbnail(&self, quality: f32) -> XrfResult<Vec<u8>> {
    ThmSoundFile {
      quality,
      min_distance: self.parameters.min_distance,
      max_distance: self.parameters.max_distance,
      game_type: u32::from(self.parameters.game_type),
      base_volume: Some(self.parameters.base_volume),
      max_ai_distance: Some(self.parameters.max_ai_distance),
      ..ThmSoundFile::new_sound()
    }
    .write_to_bytes()
  }
}

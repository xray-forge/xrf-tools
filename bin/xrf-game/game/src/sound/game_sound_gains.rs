use serde::Serialize;
use xrf_audio::{AudioBus, AudioGains};

/// The linear gains the audio says its mixer plays at, as an agent reads them: the master's and each bus's by the
/// settings' name for its volume. A view, as the audio's crate keeps its buses' gains in an array by index.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundGains {
  /// The master gain, a linear factor.
  pub master: f32,
  /// The music bus's gain, a linear factor.
  pub music: f32,
  /// The ambience bus's gain, a linear factor.
  pub ambience: f32,
  /// The world bus's gain, a linear factor.
  pub world: f32,
  /// The previews bus's gain, a linear factor.
  pub previews: f32,
}

impl GameSoundGains {
  /// The reading of `gains`.
  pub(crate) fn of(gains: &AudioGains) -> Self {
    Self {
      master: gains.master,
      music: gains.get_bus(AudioBus::Music),
      ambience: gains.get_bus(AudioBus::Ambience),
      world: gains.get_bus(AudioBus::World),
      previews: gains.get_bus(AudioBus::Previews),
    }
  }
}

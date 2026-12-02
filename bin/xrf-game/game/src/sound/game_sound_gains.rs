use serde::Serialize;
use xrf_audio::{AudioBus, AudioGains};

/// Linear mixer gains as agents read them: master and each bus by its settings volume name. A view because the audio
/// crate keeps bus gains in an indexed array.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundGains {
  /// Master gain, linear.
  pub master: f32,
  /// Music bus gain, linear.
  pub music: f32,
  /// Ambience bus gain, linear.
  pub ambience: f32,
  /// World bus gain, linear.
  pub world: f32,
  /// Previews bus gain, linear.
  pub previews: f32,
}

impl GameSoundGains {
  /// Creates the reading of `gains`.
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

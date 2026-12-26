use serde::Serialize;
use xrf_audio::{AudioBus, AudioGains};

/// Linear gains of the mixer for agents, with each bus under its volume setting's name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundGains {
  /// Linear gain of the master.
  pub(crate) master: f32,
  /// Linear gain of the music bus.
  pub(crate) music: f32,
  /// Linear gain of the ambience bus.
  pub(crate) ambience: f32,
  /// Linear gain of the world bus.
  pub(crate) world: f32,
  /// Linear gain of the previews bus.
  pub(crate) previews: f32,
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

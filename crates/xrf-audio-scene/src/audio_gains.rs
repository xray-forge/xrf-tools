use crate::audio_bus::AudioBus;

/// Linear gains of the master and of each bus, set together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioGains {
  pub master: f32,
  /// Gain of each bus, by its index in [`AudioBus::ALL`].
  pub buses: [f32; AudioBus::COUNT],
}

impl AudioGains {
  pub fn get_bus(&self, bus: AudioBus) -> f32 {
    self.buses[bus.get_index()]
  }
}

impl Default for AudioGains {
  fn default() -> Self {
    Self {
      master: 1.0,
      buses: [1.0; AudioBus::COUNT],
    }
  }
}

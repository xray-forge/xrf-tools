use serde::{Deserialize, Serialize};
use xrf_audio_scene::AudioBus;

use crate::control::server::audio_gains::AudioGains;

/// Linear volume per category under the master, from 0 (silent) to 1 (as recorded). Hosts persist it and turn it into
/// mixer gains.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioVolumes {
  pub master: f32,
  /// A level's music tracks.
  pub music: f32,
  /// Static sounds, weather ambience, rain, thunder and ambient effects.
  pub ambience: f32,
  /// Sounds of world objects, such as anomalies and campfires.
  pub world: f32,
  /// Tool previews, such as an archived sound.
  pub previews: f32,
}

impl AudioVolumes {
  pub fn get_bus(&self, bus: AudioBus) -> f32 {
    match bus {
      AudioBus::Music => self.music,
      AudioBus::Ambience => self.ambience,
      AudioBus::World => self.world,
      AudioBus::Previews => self.previews,
    }
  }

  /// Returns the master and bus gains for these volumes.
  pub fn get_gains(&self) -> AudioGains {
    AudioGains {
      master: self.master,
      buses: AudioBus::ALL.map(|bus| self.get_bus(bus)),
    }
  }

  /// Returns the gains heard while the host is in the background: these, the master at `share` of its volume, from 0
  /// (silent) to 1 (as in the foreground), as Unreal's unfocused volume multiplier scales it; the share held as
  /// `hold_background_share` holds it.
  pub fn get_background_gains(&self, share: f32) -> AudioGains {
    let gains: AudioGains = self.get_gains();

    AudioGains {
      master: gains.master * Self::hold_background_share(share),
      ..gains
    }
  }

  /// Returns a background share held to `[0, 1]`, NaN as silence, which a host keeping one holds it by too.
  pub fn hold_background_share(share: f32) -> f32 {
    if share.is_nan() { 0.0 } else { share.clamp(0.0, 1.0) }
  }

  /// Returns the volumes clamped to `[0, 1]`, with NaN as full volume.
  pub fn clamp(&self) -> Self {
    let clamp = |volume: f32| {
      if volume.is_finite() {
        volume.clamp(0.0, 1.0)
      } else {
        1.0
      }
    };

    Self {
      master: clamp(self.master),
      music: clamp(self.music),
      ambience: clamp(self.ambience),
      world: clamp(self.world),
      previews: clamp(self.previews),
    }
  }
}

impl Default for AudioVolumes {
  /// Every volume full, as the mixer starts.
  fn default() -> Self {
    Self {
      master: 1.0,
      music: 1.0,
      ambience: 1.0,
      world: 1.0,
      previews: 1.0,
    }
  }
}

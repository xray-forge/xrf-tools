use serde::{Deserialize, Serialize};
use xrf_audio_scene::AudioBus;
use xrf_setting_schema::SettingSchema;

use crate::control::server::audio_gains::AudioGains;

/// Linear volume per category under the master, from 0 (silent) to 1 (as recorded), held there by its schema (NaN as
/// silence). Hosts persist it and turn it into mixer gains.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct AudioVolumes {
  #[setting(min = 0, max = 1)]
  pub master: f32,
  /// A level's music tracks.
  #[setting(min = 0, max = 1)]
  pub music: f32,
  /// Static sounds, weather ambience, rain, thunder and ambient effects.
  #[setting(min = 0, max = 1)]
  pub ambience: f32,
  /// Sounds of world objects, such as anomalies and campfires.
  #[setting(min = 0, max = 1)]
  pub world: f32,
  /// Tool previews, such as an archived sound.
  #[setting(min = 0, max = 1)]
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
  /// (silent) to 1 (as in the foreground), as Unreal's unfocused volume multiplier scales it; a share outside them held
  /// to them and one that is not a number silent, the rule the volumes' schema holds them by.
  pub fn get_background_gains(&self, share: f32) -> AudioGains {
    let gains: AudioGains = self.get_gains();
    let share: f32 = if share.is_nan() { 0.0 } else { share.clamp(0.0, 1.0) };

    AudioGains {
      master: gains.master * share,
      ..gains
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

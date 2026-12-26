use serde::{Deserialize, Serialize};
use xrf_audio_scene::AudioBus;

use crate::contract::sound::world_sound_category::WorldSoundCategory;

/// Sound categories heard while a viewport listens, with a switch for all sound. A sound switched off is silent while
/// its schedule runs on.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSoundToggles {
  pub is_heard: bool,
  pub is_music: bool,
  pub is_ambience: bool,
  pub is_world: bool,
}

impl Default for WorldSoundToggles {
  fn default() -> Self {
    Self {
      is_heard: true,
      is_music: true,
      is_ambience: true,
      is_world: true,
    }
  }
}

impl WorldSoundToggles {
  /// Returns whether a category is heard.
  pub fn is_heard(&self, category: WorldSoundCategory) -> bool {
    self.is_heard
      && match category {
        WorldSoundCategory::Music => self.is_music,
        WorldSoundCategory::Ambience => self.is_ambience,
        WorldSoundCategory::World => self.is_world,
      }
  }

  /// Returns whether each audio bus is heard, by [`AudioBus::get_index`]; a bus without a category is always heard.
  pub fn get_heard_buses(&self) -> [bool; AudioBus::COUNT] {
    let mut heard: [bool; AudioBus::COUNT] = [true; AudioBus::COUNT];

    for category in WorldSoundCategory::ALL {
      heard[category.get_bus().get_index()] = self.is_heard(category);
    }

    heard
  }
}

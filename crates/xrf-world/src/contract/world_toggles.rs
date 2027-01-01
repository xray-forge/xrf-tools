use serde::{Deserialize, Serialize};

use crate::contract::sound::world_sound_toggles::WorldSoundToggles;
use crate::host::spawn::world_spawn_category::WorldSpawnCategory;
use crate::host::spawn::world_spawn_group::WorldSpawnGroup;
use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;
use crate::level::streaming::spawn_filter::SpawnFilter;

/// Parts of a level's world that play: weather, campfires, ambient effects, spawned objects and sound.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldToggles {
  /// Whether the weather's rain falls and wets surfaces.
  pub is_rainy: bool,
  /// Whether the weather's bolts strike.
  pub is_thundering: bool,
  /// Whether the weather's wind sways trees and grass.
  pub is_windy: bool,
  /// Whether campfires burn, the initial state of `CZoneCampfire`, instead of smouldering out.
  pub is_campfire_lit: bool,
  /// Whether the weather's ambient effects play near the camera and bring their wind.
  pub is_ambient_effect_played: bool,
  /// Whether each group of the level's spawned objects is drawn.
  pub is_spawned_props: bool,
  pub is_spawned_items: bool,
  pub is_spawned_weapons: bool,
  pub is_spawned_lamps: bool,
  /// Whether spawned objects that a new game releases are also drawn, each with its group.
  pub is_spawned_released: bool,
  /// Whether artefacts hidden until a detector reveals them are also drawn and lit, each with its group.
  pub is_spawned_detector_hidden: bool,
  /// Pick names of spawned objects hidden individually, in ascending order: the index of a level spawn object, or the
  /// number a provider gave a hosted one.
  pub hidden_spawn_objects: Vec<u32>,
  /// Sounds heard while the viewport listens.
  pub sound: WorldSoundToggles,
}

impl Default for WorldToggles {
  fn default() -> Self {
    Self {
      is_rainy: true,
      is_thundering: true,
      is_windy: true,
      is_campfire_lit: true,
      is_ambient_effect_played: true,
      is_spawned_props: true,
      is_spawned_items: true,
      is_spawned_weapons: true,
      is_spawned_lamps: true,
      is_spawned_released: false,
      is_spawned_detector_hidden: true,
      hidden_spawn_objects: Vec::new(),
      sound: WorldSoundToggles::default(),
    }
  }
}

impl WorldToggles {
  /// Returns whether a category of spawned objects is drawn.
  pub fn is_spawned(&self, category: WorldSpawnCategory) -> bool {
    match category {
      WorldSpawnCategory::Props => self.is_spawned_props,
      WorldSpawnCategory::Items => self.is_spawned_items,
      WorldSpawnCategory::Weapons => self.is_spawned_weapons,
      WorldSpawnCategory::Lamps => self.is_spawned_lamps,
    }
  }

  /// Returns the filter of the spawn groups and individual objects left out of the scene.
  pub(crate) fn get_spawn_filter(&self) -> SpawnFilter<'_> {
    SpawnFilter {
      groups: self.get_hidden_spawn_groups(),
      objects: &self.hidden_spawn_objects,
    }
  }

  /// Returns whether a group of spawned objects is drawn, from its category and its released and detector-hidden state.
  pub(crate) fn is_spawned_group(&self, group: WorldSpawnGroup) -> bool {
    self.is_spawned(group.category)
      && (!group.is_released || self.is_spawned_released)
      && (!group.is_detector_hidden || self.is_spawned_detector_hidden)
  }

  /// Returns the spawn groups that are not drawn.
  pub(crate) fn get_hidden_spawn_groups(&self) -> HiddenSpawnGroups {
    WorldSpawnGroup::list_all()
      .filter(|group| !self.is_spawned_group(*group))
      .fold(HiddenSpawnGroups::default(), |hidden, group| {
        hidden.with(group.get_index())
      })
  }
}

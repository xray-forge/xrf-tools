use xrf_collections::HashSet;
use xrf_game_objects::{EntityName, Placements};

/// Smart terrain placed by the spawn, with its name and the custom data that configures it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmartSpawn {
  pub name: String,
  pub custom_data: String,
}

impl SmartSpawn {
  /// Lists those of `placements` of one of the entities `smart_terrains`, in the order of their keys.
  pub fn of_placements(placements: &Placements, smart_terrains: &HashSet<EntityName>) -> Vec<Self> {
    placements
      .iter()
      .filter(|placement| smart_terrains.contains(&placement.entity))
      .map(|placement| Self {
        name: placement.name.clone(),
        custom_data: placement.custom_data.clone().unwrap_or_default(),
      })
      .collect()
  }
}

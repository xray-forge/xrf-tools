use xray_spawn::AlifeObjectInherited;
use xrf_game_objects::Placements;

/// Smart terrain placed by the spawn, with its name and the custom data that configures it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmartSpawn {
  pub name: String,
  pub custom_data: String,
}

impl SmartSpawn {
  /// Lists every Call of Pripyat smart terrain (`se_smart_terrain`) in the order placed.
  pub fn of_placements(placements: &Placements) -> Vec<Self> {
    placements
      .iter()
      .filter_map(|placement| match &placement.object.inherited {
        AlifeObjectInherited::SeSmartTerrain(_) => Some(Self {
          name: placement.object.header.name.clone(),
          custom_data: placement
            .object
            .inherited
            .get_abstract()
            .map(|object| object.custom_data.clone())
            .unwrap_or_default(),
        }),
        _ => None,
      })
      .collect()
  }
}

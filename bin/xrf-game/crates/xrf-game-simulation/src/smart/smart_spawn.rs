use xrf_spawn::{AlifeObjectInherited, SpawnPlacedObjects};

/// Spawn-placed smart terrain: name and custom data, whose `[smart_terrain]` configures it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmartSpawn {
  pub name: String,
  pub custom_data: String,
}

impl SmartSpawn {
  /// Lists every Call of Pripyat smart terrain (`se_smart_terrain`) in spawn order.
  pub fn of_spawn(placed: &SpawnPlacedObjects) -> Vec<Self> {
    placed
      .objects
      .iter()
      .filter_map(|placed| match &placed.object.inherited {
        AlifeObjectInherited::SeSmartTerrain(_) => Some(Self {
          name: placed.object.header.name.clone(),
          custom_data: placed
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

use xrf_game_inventory::ItemCategory;

/// Conversion of the game's item categories to those of the item lists and icon looks shared with the editor.
pub(crate) struct GameItemCategory;

impl GameItemCategory {
  /// Returns the shared category of `category`.
  pub(crate) const fn get_listed(category: ItemCategory) -> xrf_item::ItemCategory {
    match category {
      ItemCategory::Artefacts => xrf_item::ItemCategory::Artefacts,
      ItemCategory::ArtefactContainers => xrf_item::ItemCategory::ArtefactContainers,
      ItemCategory::Food => xrf_item::ItemCategory::Food,
      ItemCategory::Drink => xrf_item::ItemCategory::Drink,
      ItemCategory::Medicine => xrf_item::ItemCategory::Medicine,
      ItemCategory::Devices => xrf_item::ItemCategory::Devices,
      ItemCategory::Tools => xrf_item::ItemCategory::Tools,
      ItemCategory::Repair => xrf_item::ItemCategory::Repair,
      ItemCategory::Parts => xrf_item::ItemCategory::Parts,
      ItemCategory::Miscellaneous => xrf_item::ItemCategory::Miscellaneous,
      ItemCategory::Notes => xrf_item::ItemCategory::Notes,
      ItemCategory::Quest => xrf_item::ItemCategory::Quest,
      ItemCategory::Upgrades => xrf_item::ItemCategory::Upgrades,
      ItemCategory::Helmets => xrf_item::ItemCategory::Helmets,
      ItemCategory::Attachments => xrf_item::ItemCategory::Attachments,
      ItemCategory::OutfitsLight => xrf_item::ItemCategory::OutfitsLight,
      ItemCategory::OutfitsMedium => xrf_item::ItemCategory::OutfitsMedium,
      ItemCategory::OutfitsHeavy => xrf_item::ItemCategory::OutfitsHeavy,
      ItemCategory::Ammo => xrf_item::ItemCategory::Ammo,
      ItemCategory::Melee => xrf_item::ItemCategory::Melee,
      ItemCategory::Pistols => xrf_item::ItemCategory::Pistols,
      ItemCategory::Shotguns => xrf_item::ItemCategory::Shotguns,
      ItemCategory::Smg => xrf_item::ItemCategory::Smg,
      ItemCategory::Rifles => xrf_item::ItemCategory::Rifles,
      ItemCategory::SniperRifles => xrf_item::ItemCategory::SniperRifles,
      ItemCategory::Explosives => xrf_item::ItemCategory::Explosives,
      ItemCategory::WeaponAddons => xrf_item::ItemCategory::WeaponAddons,
      ItemCategory::WeaponsMiscellaneous => xrf_item::ItemCategory::WeaponsMiscellaneous,
      ItemCategory::Other => xrf_item::ItemCategory::Other,
    }
  }
}

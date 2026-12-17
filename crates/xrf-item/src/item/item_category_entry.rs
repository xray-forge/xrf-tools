use serde::Serialize;

use crate::item::ItemCategory;

/// Category table row: what every view calls a category.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemCategoryEntry {
  pub category: ItemCategory,
  pub label: &'static str,
}

impl ItemCategoryEntry {
  const fn new(category: ItemCategory) -> Self {
    Self {
      category,
      label: category.get_label(),
    }
  }
}

/// Every category, in the order the lists of items show them.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const ITEM_CATEGORIES: &[ItemCategoryEntry] = &[
  ItemCategoryEntry::new(ItemCategory::Artefacts),
  ItemCategoryEntry::new(ItemCategory::ArtefactContainers),
  ItemCategoryEntry::new(ItemCategory::Food),
  ItemCategoryEntry::new(ItemCategory::Drink),
  ItemCategoryEntry::new(ItemCategory::Medicine),
  ItemCategoryEntry::new(ItemCategory::Devices),
  ItemCategoryEntry::new(ItemCategory::Tools),
  ItemCategoryEntry::new(ItemCategory::Repair),
  ItemCategoryEntry::new(ItemCategory::Parts),
  ItemCategoryEntry::new(ItemCategory::Miscellaneous),
  ItemCategoryEntry::new(ItemCategory::Notes),
  ItemCategoryEntry::new(ItemCategory::Quest),
  ItemCategoryEntry::new(ItemCategory::Upgrades),
  ItemCategoryEntry::new(ItemCategory::Helmets),
  ItemCategoryEntry::new(ItemCategory::Attachments),
  ItemCategoryEntry::new(ItemCategory::OutfitsLight),
  ItemCategoryEntry::new(ItemCategory::OutfitsMedium),
  ItemCategoryEntry::new(ItemCategory::OutfitsHeavy),
  ItemCategoryEntry::new(ItemCategory::Ammo),
  ItemCategoryEntry::new(ItemCategory::Melee),
  ItemCategoryEntry::new(ItemCategory::Pistols),
  ItemCategoryEntry::new(ItemCategory::Shotguns),
  ItemCategoryEntry::new(ItemCategory::Smg),
  ItemCategoryEntry::new(ItemCategory::Rifles),
  ItemCategoryEntry::new(ItemCategory::SniperRifles),
  ItemCategoryEntry::new(ItemCategory::Explosives),
  ItemCategoryEntry::new(ItemCategory::WeaponAddons),
  ItemCategoryEntry::new(ItemCategory::WeaponsMiscellaneous),
  ItemCategoryEntry::new(ItemCategory::Other),
];

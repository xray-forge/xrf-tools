use xrf_game_contract::ItemType;

/// File of items, one for each group of types.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum ItemFile {
  Ammo,
  Artefacts,
  Consumables,
  Miscellaneous,
  Outfits,
  Weapons,
}

impl ItemFile {
  /// Returns the file for items of `type`.
  pub(crate) const fn of_type(r#type: ItemType) -> Self {
    match r#type {
      ItemType::Ammo => Self::Ammo,
      ItemType::Artefact => Self::Artefacts,
      ItemType::Consumable => Self::Consumables,
      ItemType::Outfit | ItemType::Helmet => Self::Outfits,
      ItemType::Firearm
      | ItemType::Launcher
      | ItemType::Knife
      | ItemType::Binoculars
      | ItemType::Grenade
      | ItemType::WeaponAddon => Self::Weapons,
      ItemType::Bolt | ItemType::Detector | ItemType::Miscellaneous => Self::Miscellaneous,
    }
  }

  /// Returns the file's path under a tree's `definitions`.
  pub(crate) const fn get_path(self) -> &'static str {
    match self {
      Self::Ammo => "items/ammo.ltx",
      Self::Artefacts => "items/artefacts.ltx",
      Self::Consumables => "items/consumables.ltx",
      Self::Miscellaneous => "items/miscellaneous.ltx",
      Self::Outfits => "items/outfits.ltx",
      Self::Weapons => "items/weapons.ltx",
    }
  }
}

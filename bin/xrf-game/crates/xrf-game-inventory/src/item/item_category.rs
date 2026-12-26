use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Category of an item in lists shown to a person, in the order the lists show them.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
  /// Artefacts that anomalies leave.
  Artefacts,
  /// Containers for carrying artefacts.
  ArtefactContainers,
  /// Items to eat.
  Food,
  /// Items to drink.
  Drink,
  /// Items that heal.
  Medicine,
  /// Detectors, torches and other electronics.
  Devices,
  /// Tools for working on gear.
  Tools,
  /// Items that repair gear.
  Repair,
  /// Parts left from taking gear apart.
  Parts,
  /// Items that fit none of the other categories.
  Miscellaneous,
  /// Documents and letters.
  Notes,
  /// Items a quest needs.
  Quest,
  /// Items that improve gear.
  Upgrades,
  /// Headgear.
  Helmets,
  /// Backpacks and items that hang on the belt.
  Attachments,
  /// Light suits.
  OutfitsLight,
  /// Medium and scientific suits.
  OutfitsMedium,
  /// Heavy suits.
  OutfitsHeavy,
  /// Rounds, and grenades for launchers.
  Ammo,
  /// Knives.
  Melee,
  /// Handguns.
  Pistols,
  /// Shotguns.
  Shotguns,
  /// Submachine guns.
  Smg,
  /// Assault rifles and machine guns.
  Rifles,
  /// Sniper rifles.
  SniperRifles,
  /// Grenades and launchers.
  Explosives,
  /// Scopes, silencers and launchers attached to a weapon.
  WeaponAddons,
  /// Weapons that fit none of the other categories.
  WeaponsMiscellaneous,
  /// Items whose category is unknown.
  Other,
}

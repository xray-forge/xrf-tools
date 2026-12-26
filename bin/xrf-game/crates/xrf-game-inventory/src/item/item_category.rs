use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// The sort of item it is to a person looking through a list, in the order lists show them.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemCategory {
  /// What anomalies leave.
  Artefacts,
  /// What artefacts are carried in.
  ArtefactContainers,
  /// What is eaten.
  Food,
  /// What is drunk.
  Drink,
  /// What heals.
  Medicine,
  /// Detectors, torches and other electronics.
  Devices,
  /// What gear is worked on with.
  Tools,
  /// What gear is repaired with.
  Repair,
  /// What gear is taken apart into.
  Parts,
  /// What has no sort of its own.
  Miscellaneous,
  /// Documents and letters.
  Notes,
  /// What a quest needs.
  Quest,
  /// What improves gear.
  Upgrades,
  /// What is worn on the head.
  Helmets,
  /// Backpacks and what hangs on the belt.
  Attachments,
  /// Light suits.
  OutfitsLight,
  /// Medium and scientific suits.
  OutfitsMedium,
  /// Heavy suits.
  OutfitsHeavy,
  /// Rounds and grenades a launcher fires.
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
  /// Scopes, silencers and launchers put on a weapon.
  WeaponAddons,
  /// Weapons of no other sort.
  WeaponsMiscellaneous,
  /// What nothing says the sort of.
  Other,
}

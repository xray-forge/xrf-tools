use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Type of an item, by which systems choose their rules for it.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemType {
  /// Gun fired from the hands. A weapon definition says how it fires.
  Firearm,
  /// Launcher of grenades or rockets, held as a firearm is.
  Launcher,
  /// Knife.
  Knife,
  /// Binoculars.
  Binoculars,
  /// Grenade thrown by hand.
  Grenade,
  /// Box of rounds, or a grenade that a launcher fires.
  Ammo,
  /// Scope, silencer or grenade launcher put on a firearm.
  WeaponAddon,
  /// Suit worn on the body. An armor definition says what it protects from.
  Outfit,
  /// Headgear. An armor definition says what it protects from.
  Helmet,
  /// Artefact that an anomaly leaves.
  Artefact,
  /// Detector of artefacts.
  Detector,
  /// Bolt thrown to find anomalies.
  Bolt,
  /// Item used up by eating, drinking or treating oneself.
  Consumable,
  /// Item that no system treats in its own way.
  Miscellaneous,
}

impl ItemType {
  /// Returns whether the item has a weapon's own state, a magazine and addons (`CSE_ALifeItemWeapon`), as knives do
  /// too. Binoculars are a weapon in X-Ray and none here.
  pub const fn has_weapon_state(self) -> bool {
    matches!(self, Self::Firearm | Self::Launcher | Self::Knife)
  }

  /// Returns whether the item is worn for its protection.
  pub const fn is_armor(self) -> bool {
    matches!(self, Self::Outfit | Self::Helmet)
  }
}

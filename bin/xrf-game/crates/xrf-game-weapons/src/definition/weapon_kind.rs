use serde::Serialize;
use xrf_game_definition::DefinitionChoice;

/// Way a firearm loads and fires.
#[derive(Clone, Copy, Debug, DefinitionChoice, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
  /// Magazine filled whole, X-Ray's `CWeaponMagazined`.
  Magazined,
  /// Tube that may be filled one round at a time, X-Ray's `CWeaponShotgun`.
  Shotgun,
  /// Two barrels, with motions for the rounds left, X-Ray's `CWeaponBM16`.
  DoubleBarrel,
}

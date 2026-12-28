use serde::Serialize;
use xray_spawn::ClsId;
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

impl WeaponKind {
  /// Returns the weapon kind of `class`, grouped as the server's class aliases do. Returns `None` for knives,
  /// binoculars, launchers and every other class that is no supported firearm.
  pub fn from_cls_id(class: &ClsId) -> Option<Self> {
    match class {
      ClsId::WpAk74
      | ClsId::WpLR300
      | ClsId::WpPM
      | ClsId::WpHPSA
      | ClsId::WpSVD
      | ClsId::WpSVU
      | ClsId::WpVAL
      | ClsId::WpGroza => Some(Self::Magazined),
      ClsId::WpAshTG => Some(Self::Shotgun),
      ClsId::WpBM16 => Some(Self::DoubleBarrel),
      _ => None,
    }
  }
}

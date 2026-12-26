use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_spawn::ClsId;

/// How a firearm loads and fires.
#[derive(Clone, Copy, Debug, DefinitionChoice, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
  /// By a magazine filled whole, X-Ray's `CWeaponMagazined`.
  Magazined,
  /// By a tube that may be filled a round at a time, X-Ray's `CWeaponShotgun`.
  Shotgun,
  /// By two barrels, with motions for the rounds left, X-Ray's `CWeaponBM16`.
  DoubleBarrel,
}

impl WeaponKind {
  /// The kind objects of `class` are, as the server's class aliases collapse them; `None` for a knife, binoculars, a
  /// launcher or anything else no firearm here models.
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

use xray_spawn::ClsId;
use xrf_game_weapons::WeaponKind;

/// Import of the way a firearm fires from X-Ray's class.
pub(crate) struct WeaponKindImport;

impl WeaponKindImport {
  /// Returns the weapon kind of `class`, grouped as the server's class aliases do. Returns `None` for knives,
  /// binoculars, launchers and every other class that is no supported firearm.
  pub(crate) const fn read(class: &ClsId) -> Option<WeaponKind> {
    match class {
      ClsId::WpAk74
      | ClsId::WpLR300
      | ClsId::WpPM
      | ClsId::WpHPSA
      | ClsId::WpSVD
      | ClsId::WpSVU
      | ClsId::WpVAL
      | ClsId::WpGroza => Some(WeaponKind::Magazined),
      ClsId::WpAshTG => Some(WeaponKind::Shotgun),
      ClsId::WpBM16 => Some(WeaponKind::DoubleBarrel),
      _ => None,
    }
  }
}

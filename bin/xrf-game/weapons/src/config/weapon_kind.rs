use xrf_spawn::ClsId;

/// How a firearm loads and fires, by the client class its section's `class` makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponKind {
  /// `CWeaponMagazined` and its grenade launcher child, the launcher left out: a magazine filled whole.
  Magazined,
  /// `CWeaponShotgun`: a tube filled a cartridge at a time where the section asks for it (`tri_state_reload`).
  Shotgun,
  /// `CWeaponBM16`: a shotgun of two barrels with motions per rounds left.
  DoubleBarrel,
}

impl WeaponKind {
  /// The kind `class` makes, as the server's class aliases collapse them; `None` for a knife, binoculars, a launcher or
  /// anything else no firearm here models.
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

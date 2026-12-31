use xray_spawn::ClsId;

/// X-Ray's classes of firearms, by what each does whatever its section says.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FirearmClass {
  /// Fires by its `fire_modes`: `CWeaponMagazined`.
  Magazined,
  /// Fires by its `fire_modes` and may load one round at a time: `CWeaponAutomaticShotgun`.
  AutomaticShotgun,
  /// Fires one round a pull, whatever its `fire_modes`: `CWeaponCustomPistol`, of pistols and sniper rifles.
  Pistol,
  /// Fires as a pistol and may load one round at a time: `CWeaponShotgun`.
  Shotgun,
  /// Fires and loads as a shotgun, with motions for the barrels loaded: `CWeaponBM16`.
  DoubleBarrel,
  /// Fires and loads as a shotgun, and launches its rounds, raised for their drop while it is aimed: `CWeaponRG6`.
  GrenadeLauncher,
  /// Fires as a pistol, and launches a rocket that its model shows while it is loaded: `CWeaponRPG7`.
  RocketLauncher,
}

impl FirearmClass {
  /// Returns the firearm class of a section's `class`.
  ///
  /// [`ClsId`] joins the classes that a save holds alike, and two of them fire as others do.
  pub(crate) fn read(class_name: &str) -> Option<Self> {
    match class_name.trim() {
      "WP_SHOTG" | "W_SHOTGN" => Some(Self::Shotgun),
      "WP_USP45" | "W_USP45" => Some(Self::Pistol),
      name => Self::of_cls_id(&ClsId::from_class_name(name)?),
    }
  }

  /// Returns the firearm class of `class`, or `None` for knives, binoculars and every other class that is no supported
  /// firearm.
  pub(crate) const fn of_cls_id(class: &ClsId) -> Option<Self> {
    match class {
      ClsId::WpAk74 | ClsId::WpLR300 | ClsId::WpVAL | ClsId::WpGroza => Some(Self::Magazined),
      ClsId::WpPM | ClsId::WpHPSA | ClsId::WpSVD | ClsId::WpSVU => Some(Self::Pistol),
      ClsId::WpAshTG => Some(Self::AutomaticShotgun),
      ClsId::WpBM16 => Some(Self::DoubleBarrel),
      ClsId::WpRG6 => Some(Self::GrenadeLauncher),
      ClsId::WpRPG7 => Some(Self::RocketLauncher),
      _ => None,
    }
  }

  /// Returns whether the class fires one round a pull, whatever its section says.
  pub(crate) const fn is_single_shot(self) -> bool {
    matches!(
      self,
      Self::Pistol | Self::Shotgun | Self::DoubleBarrel | Self::GrenadeLauncher | Self::RocketLauncher
    )
  }

  /// Returns whether the class reads `tri_state_reload`.
  pub(crate) const fn may_load_by_round(self) -> bool {
    matches!(
      self,
      Self::AutomaticShotgun | Self::Shotgun | Self::DoubleBarrel | Self::GrenadeLauncher
    )
  }
}

use crate::addon::WeaponAddonKind;

/// Config keys of one addon kind.
pub(super) struct WeaponAddonKeys {
  /// Key of the [`WeaponAddonStatus`](crate::WeaponAddonStatus) number.
  pub(super) status: &'static str,
  /// Key of the fitting item's section.
  pub(super) name: &'static str,
  /// Key of the icon's horizontal offset over the weapon's icon.
  pub(super) x: &'static str,
  pub(super) y: &'static str,
}

impl WeaponAddonKeys {
  pub(super) fn of(kind: WeaponAddonKind) -> Self {
    match kind {
      WeaponAddonKind::Scope => Self {
        status: "scope_status",
        name: "scope_name",
        x: "scope_x",
        y: "scope_y",
      },
      WeaponAddonKind::Silencer => Self {
        status: "silencer_status",
        name: "silencer_name",
        x: "silencer_x",
        y: "silencer_y",
      },
      WeaponAddonKind::GrenadeLauncher => Self {
        status: "grenade_launcher_status",
        name: "grenade_launcher_name",
        x: "grenade_launcher_x",
        y: "grenade_launcher_y",
      },
    }
  }
}

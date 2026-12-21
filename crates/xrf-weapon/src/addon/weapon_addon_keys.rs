use crate::addon::WeaponAddonKind;

/// The config keys one kind of addon is read from.
pub(super) struct WeaponAddonKeys {
  /// Whether the weapon takes the kind.
  pub(super) status: &'static str,
  /// The item that fits.
  pub(super) name: &'static str,
  /// Where the item's icon lies over the weapon's.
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

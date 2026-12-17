use serde::Serialize;

use crate::addon::WeaponAddonKind;

/// Addon kind table row: what every view calls a kind, and what a weapon's model hangs it from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonKindEntry {
  pub kind: WeaponAddonKind,
  pub label: &'static str,
  /// The bones the engine looks it up by; a model has one of them at most.
  pub bones: &'static [&'static str],
}

impl WeaponAddonKindEntry {
  const fn new(kind: WeaponAddonKind, label: &'static str, bones: &'static [&'static str]) -> Self {
    Self { kind, label, bones }
  }
}

/// Every addon kind, in the order the engine dresses a weapon.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const WEAPON_ADDON_KINDS: &[WeaponAddonKindEntry] = &[
  WeaponAddonKindEntry::new(WeaponAddonKind::Scope, "Scope", &["wpn_scope"]),
  WeaponAddonKindEntry::new(WeaponAddonKind::Silencer, "Silencer", &["wpn_silencer"]),
  WeaponAddonKindEntry::new(
    WeaponAddonKind::GrenadeLauncher,
    "Grenade launcher",
    &["wpn_launcher", "wpn_grenade_launcher"],
  ),
];

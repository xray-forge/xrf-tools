use serde::Serialize;

use crate::addon::WeaponAddonKind;

/// Addon kind table row, with the display name and the model's bones.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonKindEntry {
  pub kind: WeaponAddonKind,
  pub label: &'static str,
  /// Bones the engine looks the addon up by; a model has at most one of them.
  pub bones: &'static [&'static str],
}

impl WeaponAddonKindEntry {
  const fn new(kind: WeaponAddonKind, label: &'static str, bones: &'static [&'static str]) -> Self {
    Self { kind, label, bones }
  }
}

/// Every addon kind, in the order the engine sets their bones.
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

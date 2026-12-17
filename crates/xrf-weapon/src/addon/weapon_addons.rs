use serde::Serialize;

use crate::addon::{WeaponAddonKind, WeaponAddonSlot, WeaponBoneVisibility};

/// The addons a weapon takes, as `CWeapon::Load` reads them.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddons {
  /// One of every kind, in the order of [`WEAPON_ADDON_KINDS`](crate::WEAPON_ADDON_KINDS).
  pub slots: Vec<WeaponAddonSlot>,
}

impl WeaponAddons {
  /// The bones of the weapon's model its addons show or hide, given which kinds are attached, in the order
  /// `CWeapon::UpdateHUDAddonsVisibility` sets them.
  pub fn list_bones(&self, is_attached: impl Fn(WeaponAddonKind) -> bool) -> Vec<WeaponBoneVisibility> {
    self
      .slots
      .iter()
      .flat_map(|slot| {
        let is_fitted: bool = slot.status.is_fitted(is_attached(slot.kind));

        slot.bones.iter().map(move |bone| bone.to_visibility(is_fitted))
      })
      .collect()
  }
}
